# STP-69 — The spec tree and its lint

## Description

Source: `docs/PLAN.md`, phase 6, item 6.1 (ledger 2026-12-16); ticket 1 of `.stapel/features/living-spec.md`
(R1, R2, R3, the form part of R4); the scenarios are `docs/decisions/0005`.

### Frame

**Problem.** The behaviour of a project is read only from closed tickets. Phase 6 adds a tree of
capabilities and requirements under `docs/spec/`; every later ticket of phase 6 reads it,
so its format is checked first: an unreadable tree, or an id that changes or comes
back, breaks every link to it.

**Plan item:** 6.1.

**Risk tags:** `interface` (a table `[spec]` in `.stapel/stapel.toml`, new lines of `stapel lint` and
`stapel check`, new files of `stapel init`).

**Non-goals.** Links to requirements and the `verified` rule (ticket 2); trace and hover (3); the delta and
hashes (4); NFR (8): files under `<dir>/nfr/` are not read; the tree of this repository (6); a check that
the map lists every capability; a check of a sentence beyond its first word; highlighting; LSP diagnostics
for tree files.

**Promise (closed list).** The words Tree, Capability file, Requirement, Id and Removed line are the Terms
of the Spec.

1. The tree is on when `.stapel/stapel.toml` has `[spec]`; `dir` (default `docs/spec`) is a folder
   relative to the top. A malformed `[spec]` is refused at load: `stapel lint` and `stapel check` exit 2.
   Without `[spec]` nothing changes.
2. The tree has `README.md` (the map) and `glossary.md` at its top; the other `.md` files are capability
   files, except `nfr/` and `README.md` in sub-folders.
3. A capability file: front matter with only `id`; one `# ` title; requirements `## <id> — <title>`; a
   required `## Out of scope`; an optional last `## Removed` of Removed lines. A requirement keeps its id
   when it moves to another file.
4. The first sentence of a requirement starts with `When`, `If`, `While` or `The`; an optional last line
   `Mark: read` or `Mark: assumption`; no line means `verified`.
5. An id is unique in the tree, headings and Removed lines together.
6. An id of the base tree that the checked tree has neither as a heading nor as a Removed line is a
   finding.
7. `stapel lint` checks the working tree and `stapel check` the tree at `HEAD`; a finding is one line
   `spec: <path>:<line>: <message>` and fails both. A missing folder, map or glossary and a file that is
   not UTF-8 are findings.
8. `stapel init` writes `[spec]` into the `stapel.toml` of a new project, and the map and the glossary
   into `dir` when `[spec]` is set and they are missing; it never overwrites them. The starter tree passes
   the lint.

Not promised: submodules; symbolic links (not followed); file names that are not UTF-8; whether the
`<KEY>` of a Removed line exists; `docs/spec` of this repository.

**Prior art.** OpenSpec (current specs per capability, requirement headings, deltas merged at archive),
CodeSpeak (the spec diff drives the agent), EARS (the sentence template of the criteria of this process,
`.claude/skills/stapel/SKILL.md` rule 3); STP-28 (`stapel lint`), STP-63 (`refuse_bad` of a config
table before the check), STP-49 and STP-66 (the starter files of `stapel init`).

**Size.** About 450 source and 900 test lines; 10 Plan steps. Route: full, auto (risk tag).

<!-- stapel:places:begin -->
- places: 5 indexed, 0 unknown, 0 new, 1 not indexed
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/check.rs
- place: crates/stapel-cli/src/init.rs
- place: crates/stapel-core/src/config.rs
- place: crates/stapel-core/src/stapel.toml
- place: crates/stapel-core/src/lib.rs
- radius: 52 dependent, 1 unit, 10 test, 84 system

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
test crates/stapel-cli/tests/init.rs
```
- left out: 107 of 147 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-16: Decision (the person): requirement ids carry the prefix of their capability and keep it when
  the requirement moves.
- 2026-12-16: Decision (the person): the tree of this repository is in English; the lint reads ids,
  headings and the first word of a requirement, not the language.
- 2026-12-16: Decision (the person): `stapel lint` and `stapel check` both check the tree.
- 2026-12-16: Decision (the person): only `read` and `assumption` are written, as a line `Mark: …`; no
  line means `verified`.
- 2026-12-16: Decision (the person): a removed requirement moves to a last section `## Removed` as one
  line with the ticket that removed it.
- 2026-12-16: Decision (the person): a capability has only `id` in its front matter, no status.
- 2026-12-16: Decision (the person): the first sentence of a requirement follows the template
  `When/If/While <condition>, the <subject> <action> <object> [<constraint>]`, or `The <subject> …` with
  no condition; the lint checks only the first word; highlighting of the parts is not done now.
- 2026-12-16: Decision (agent): an existing `stapel.toml` gets no `[spec]` from `stapel init`, since
  init keeps hand edits of it; a project turns the tree on by adding the table.
- 2026-12-16: Decision (agent): the starter tree holds no example capability, because the tree holds only
  built behaviour.

## Spec

Terms:

- **Tree**: the folder named by `[spec] dir` (default `docs/spec`) with its map `README.md`, its
  `glossary.md` and its capability files.
- **Capability file**: a `.md` file under the tree, at any depth, that is not the map, not the glossary,
  not a file named `README.md` in a sub-folder, and not under `<dir>/nfr/`.
- **Requirement**: a section of a capability file whose heading is `## <ID>-<n> — <title>`; its text runs
  to the next heading of level 2.
- **Id**: `<ID>-<n>`, where `<ID>` is an upper-case letter followed by upper-case letters or digits and
  `<n>` is a whole number from 1 with no leading zero.
- **Removed line**: a line `- <ID>-<n> — <title> — removed in <KEY>` of the section `## Removed`, where
  `<KEY>` is an upper-case letter followed by upper-case letters or digits, `-`, and a whole number.
- **Base tree**: the tree at the base commit of the ticket (`base_of`, as `stapel lint` reads it today).
- **Finding line**: `spec: <path>:<line>: <message>`, with `<path>` relative to the top of the repository
  and `<line>` counted from 1 (`<path>` alone with no line for a missing folder or file); the lines are
  sorted by path, then line; the messages are fixed in the golden file `spec_findings.txt`.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `.stapel/stapel.toml` has no `[spec]` THE `stapel lint` stdout, stderr and exit code are the same as before, also when `docs/spec/` holds a broken file. | `spec_tree::no_table_no_check` |
| AC-2 | IF `[spec]` holds an unknown key, or `dir` is not a string, is empty, is absolute or holds a `..` part THEN `stapel lint` exits 2 and writes no finding line; stderr holds `spec.dir must be a relative folder inside the repository` for the four `dir` cases. | `spec_tree::bad_table_is_refused` |
| AC-3 | WHEN `[spec]` has no `dir` THE tree is `docs/spec`, and WHEN `dir = "specs/product"` THE tree is that folder and a broken file under `docs/spec/` gives no finding. | `spec_tree::reads_the_folder_of_dir` |
| AC-4 | IF the tree folder, its `README.md` or its `glossary.md` is missing THEN `stapel lint` writes a finding line for each and exits 1. | `spec_tree::missing_map_and_glossary` |
| AC-5 | WHEN the tree is valid (capability files at two depths, an area `README.md`, a broken file under `nfr/`, a `## Removed` section, `Mark:` lines, headings of level 3 inside a requirement) THE `stapel lint` writes no finding line and its exit code is that of the ticket checks alone. | `spec_tree::valid_tree_passes` |
| AC-6 | IF a capability file has no front matter, a front matter key other than `id`, or an `id` not of the form of `<ID>` THEN `stapel lint` writes one finding line at the line of the fault and exits 1. | `spec_tree::front_matter_faults` |
| AC-7 | IF a capability file has no `# ` title or two, a level-2 heading that is neither a requirement nor `## Out of scope` nor `## Removed`, a requirement heading with a malformed id or no ` — <title>`, no `## Out of scope`, a requirement after `## Out of scope`, or a section after `## Removed` THEN `stapel lint` writes one finding line for each at the line of the heading and exits 1. | `spec_tree::section_faults` |
| AC-8 | IF the first sentence of a requirement starts with a word other than `When`, `If`, `While` or `The`, or a requirement has no text THEN `stapel lint` writes a finding line at the line of the heading and exits 1. | `spec_tree::sentence_faults` |
| AC-9 | IF a requirement has a `Mark:` line with a value other than `read` or `assumption`, two `Mark:` lines, or a `Mark:` line that is not its last line of text THEN `stapel lint` writes a finding line at the line of the `Mark:` line and exits 1. | `spec_tree::mark_faults` |
| AC-10 | IF a line of `## Removed` is not a Removed line THEN `stapel lint` writes a finding line at that line and exits 1. | `spec_tree::removed_line_faults` |
| AC-11 | IF one id is in two places of the tree (two requirement headings, in one file or in two, or a heading and a Removed line) THEN `stapel lint` writes a finding line at the second place, naming the first, and exits 1. | `spec_tree::duplicate_ids` |
| AC-12 | IF an id of the base tree is in the checked tree neither as a requirement heading nor as a Removed line THEN `stapel lint` writes a finding line with the path of the capability file of the base tree and exits 1, while an id moved to another file or to `## Removed` gives no finding. | `spec_tree::disappeared_ids` |
| AC-13 | IF a tree file is not UTF-8 THEN `stapel lint` writes a finding line for that file and exits 1, and the other files are still checked. | `spec_tree::non_utf8_file` |
| AC-14 | WHEN the tree has several faults THE stdout of `stapel lint` holds the finding lines in the order and the form of the golden file `spec_findings.txt`. | `spec_tree::findings_of_a_broken_tree` |
| AC-15 | WHEN the tree at `HEAD` has a finding THE `stapel check` prints its finding lines and fails, also when the working tree holds the fix uncommitted; WHEN the tree at `HEAD` is valid THE check passes as before. | `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes` |
| AC-16 | WHEN `stapel init` runs in a repository with no `.stapel/stapel.toml` THE new file holds `[spec]` with `dir = "docs/spec"`, `docs/spec/README.md` and `docs/spec/glossary.md` are written, a second run leaves edited copies of both unchanged, and `stapel lint` on the result writes no finding line. | `init::starter_tree` |
| AC-17 | WHEN `stapel init` runs with an existing `.stapel/stapel.toml` that has no `[spec]` THE init writes no tree file and adds no `[spec]`. | `init::no_tree_without_spec_table` |
| AC-18 | WHEN `stapel_core::spec_tree::read` reads a valid tree THE result names each capability file with its id, and each requirement with its id, title, line and mark, and each Removed line with its id and key. | `spec_tree_read::reads_a_capability` |
| AC-19 | WHEN `stapel_core::spec_tree::read` reads a tree with faults THE result holds each finding with its path and line, and the requirements of the files that could be read. | `spec_tree_read::findings_carry_lines` |

## Test plan

Test files: `crates/stapel-cli/tests/spec_tree.rs` (with the golden file `spec_findings.txt` in
`crates/stapel-cli/tests/golden/`), `crates/stapel-cli/tests/check_spec.rs`,
`crates/stapel-cli/tests/init.rs`, and `crates/stapel-core/tests/spec_tree_read.rs`, which calls
`stapel_core::spec_tree::read`. The fixtures are temporary git repositories with a ticket, as in
`lint.rs`; `check_spec.rs` uses the fake cargo of `tests/common`. Light tests through `stapel cargo` with
`-j 4` and `--test-threads=4`: in `stapel-cli` the test targets `spec_tree`, `check_spec`, `init` and
`lint`, in `stapel-core` the target `spec_tree_read`; before each GREEN also the targets `ticket_drift`
(the ticket lint) and `fixtures` (the private-data test); step 8 also `init_process`.

| Category | Cases | Tests |
|---|---|---|
| No table | a broken `docs/spec/x.md` and no `[spec]`: output and exit equal to a run without the folder | `spec_tree::no_table_no_check` |
| Bad table | an unknown key; `dir` an integer, `""`, `/abs`, `a/../b`; exit 2, no `spec:` line | `spec_tree::bad_table_is_refused` |
| Folder | default `docs/spec`; `dir = "specs/product"` with a broken file left in `docs/spec` | `spec_tree::reads_the_folder_of_dir` |
| Missing | no folder; a folder with no `README.md`; with no `glossary.md`; the tree folder is a file | `spec_tree::missing_map_and_glossary` |
| Valid | two depths; an area `README.md` with any text; `nfr/x.md` broken; Removed; both marks; `###` inside a requirement; a path with a space | `spec_tree::valid_tree_passes` |
| Front matter | none; `status: x`; `id: export`, `id: 1A`, `id:` empty | `spec_tree::front_matter_faults` |
| Sections | no title; two titles; `## Notes`; `## EXPORT-01 — x`, `## EXPORT-0 — x`, `## EXPORT-3`, `## EXPORT-3 - x`; no Out of scope; a requirement after Out of scope; a section after Removed | `spec_tree::section_faults` |
| Sentence | `Export writes …`; `when …` (lower case); an empty requirement; a requirement starting with a list | `spec_tree::sentence_faults` |
| Mark | `Mark: done`; two `Mark:` lines; `Mark: read` followed by text | `spec_tree::mark_faults` |
| Removed lines | no `— removed in`; a bad key `stp-3`; a bad id; free text in the section | `spec_tree::removed_line_faults` |
| Duplicates | two headings in one file; in two files; a heading equal to a Removed line | `spec_tree::duplicate_ids` |
| Disappeared | an id deleted; an id renumbered; an id moved to another file; an id moved to Removed; a whole file deleted; a file renamed | `spec_tree::disappeared_ids` |
| Not UTF-8 | a capability file with an invalid byte next to a broken valid file: two findings | `spec_tree::non_utf8_file` |
| Golden | a tree with one fault of each kind in three files | `spec_tree::findings_of_a_broken_tree` |
| Check | a finding committed and fixed only in the working tree: the check fails with the line; a valid tree: it passes | `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes` |
| Init | a new project: the `[spec]` lines, both files, a second run over edited files, the lint on the result | `init::starter_tree` |
| Init, old config | an existing `stapel.toml` with no `[spec]`: no `docs/spec`, the file keeps no `[spec]` | `init::no_tree_without_spec_table` |
| Library | the parts of a valid capability; the findings and partial result of a broken tree | `spec_tree_read::reads_a_capability`, `spec_tree_read::findings_carry_lines` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `spec_tree_read::reads_a_capability`, `spec_tree_read::findings_carry_lines` |
| system | example | `spec_tree::no_table_no_check`, `spec_tree::bad_table_is_refused`, `spec_tree::reads_the_folder_of_dir`, `spec_tree::missing_map_and_glossary`, `spec_tree::valid_tree_passes`, `spec_tree::front_matter_faults`, `spec_tree::section_faults`, `spec_tree::sentence_faults`, `spec_tree::mark_faults`, `spec_tree::removed_line_faults`, `spec_tree::duplicate_ids`, `spec_tree::disappeared_ids`, `spec_tree::non_utf8_file`, `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes`, `init::starter_tree`, `init::no_tree_without_spec_table` |
| system | golden | `spec_tree::findings_of_a_broken_tree` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[spec] dir` | string | one name / any depth | absent: `docs/spec`; `""`: exit 2 | not a string, absolute, a `..` part, an unknown key: exit 2 | a path relative to the top, `/` as separator | `spec_tree::bad_table_is_refused`, `spec_tree::reads_the_folder_of_dir` |
| capability file | Markdown, UTF-8 | front matter, title, Out of scope / not bounded | an empty file: a front matter finding | each fault of AC-6 to AC-10, not UTF-8 | headings matched byte for byte; `—` is U+2014 | `spec_tree::front_matter_faults`, `spec_tree::section_faults`, `spec_tree::non_utf8_file` |
| id | `<ID>-<n>` | `A-1` / any length | — | lower case, leading zero, `0`, no prefix | exact text | `spec_tree::section_faults`, `spec_tree::duplicate_ids` |
| `Mark:` line | `read` or `assumption` | — | no line: verified | another value, two lines, not last | exact text | `spec_tree::mark_faults` |
| Removed line | `- <id> — <title> — removed in <KEY>` | — | an empty section: no finding | another form | exact text | `spec_tree::removed_line_faults` |
| `KEY` of `stapel lint` | ticket key | as STP-28 | the ticket of the branch | as STP-28 | — | `spec_tree::valid_tree_passes` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | the tree at the base commit is absent (a new tree) | no disappeared finding | `spec_tree::valid_tree_passes` |
| git | the ticket has no base commit | no disappeared finding | not promised |
| git | shallow clone | refused as today by `stapel lint` (exit 2) | not promised |
| git | dirty tree: the fix only in the working tree | `stapel lint` reads it; `stapel check` reads `HEAD` | `check_spec::tree_finding_fails_the_check` |
| git | a capability file renamed (similarity) | ids compared, not paths: no finding | `spec_tree::disappeared_ids` |
| git | submodules | not read | not promised |
| git | paths with spaces | read as any path | `spec_tree::valid_tree_passes` |
| git | file names that are not UTF-8 | not promised | not promised |
| os | case-insensitive file system: `readme.md` | not the map: a missing-map finding and a capability finding | not promised |
| os | symbolic links in the tree | not followed | not promised |
| os | a tree file that cannot be read (permissions) | a finding line | not promised |
| file system | the tree path is a file | a missing-folder finding | `spec_tree::missing_map_and_glossary` |

**Review Focus:** a requirement heading with a trailing space or a tab (matched byte for byte: a malformed
heading, `spec_tree::section_faults`); Windows line ends `\r\n` (not promised); a `## Removed` section
before `## Out of scope` (a section after Removed: `spec_tree::section_faults`); a front matter closed by
`...` (no front matter: `spec_tree::front_matter_faults`).

**Author self-check.** Done on 2026-12-16: each promise item maps to a criterion (1: AC-1, AC-2; 2: AC-3,
AC-4, AC-5; 3: AC-6, AC-7, AC-10; 4: AC-8, AC-9; 5: AC-11; 6: AC-12; 7: AC-13, AC-14, AC-15; 8: AC-16,
AC-17); AC-18 and AC-19 fix the library the later tickets of phase 6 read.

## Design

### Facts

- F-1: `stapel lint` (`crates/stapel-cli/src/lint.rs`, `run`) opens the repository with `repo::open`,
  refuses with exit 2 through `refuse`, reads the base with `check::base_of`, prints its findings with
  `say!` and exits 1 unless it prints `lint: <KEY> clean` and exits 0 (STP-28, STP-61).
- F-2: config tables use `deny_unknown_fields`; `Config::validate` (`crates/stapel-core/src/config.rs`)
  checks values after the parse; a parse or validate error makes `repo::open` fail, so `stapel lint` and
  `stapel check` exit 2 on it (STP-63, STP-66).
- F-3: `starter_toml` writes the `stapel.toml` of a new project; `stapel init` keeps an existing one and
  creates a missing file with `plan_create` (`crates/stapel-cli/src/init.rs`); it never overwrites hand
  edits.
- F-4: `stapel check` runs its stages in a copy at `HEAD` (`self.wt.path`) and fails on a guard or on the
  pyramid guard after the test runs (`crates/stapel-cli/src/check.rs`, STP-41, STP-54).
- F-5: git reads a file at a commit with `git cat-file blob <commit>:<path>` and lists a folder with
  `git ls-tree -r --name-only <commit> -- <dir>` (`check.rs`, `lint.rs`).

### Shape

- `crates/stapel-core/src/config.rs`: `pub spec: Option<Spec>`, `Spec { dir: Option<toml::Value> }`
  with `deny_unknown_fields`; `validate` gives `spec.dir must be a relative folder inside the repository`;
  a method `spec_dir(&self) -> Option<String>` (`None` without `[spec]`, `docs/spec` by default).
  `starter_toml` gets the lines `[spec]` and `dir = "docs/spec"` with a comment.
- `crates/stapel-core/src/spec_tree.rs` (new, public): `read(files: &[(String, Vec<u8>)], dir: &str) ->
  Tree`, where the caller gives the path and the bytes of each file of the tree, so that the same code
  reads the working tree, `HEAD` and the base; `Tree { capabilities: Vec<Capability>, findings:
  Vec<Finding> }`, `Capability { path, id, requirements: Vec<Requirement>, removed: Vec<Removed> }`,
  `Requirement { id, title, line, mark: Mark }`, `Mark { Verified, Read, Assumption }`, `Removed { id,
  title, key, line }`, `Finding { path, line: Option<usize>, message }`; a function `disappeared(base:
  &Tree, now: &Tree) -> Vec<Finding>`; a function `lines(findings) -> Vec<String>` that sorts and formats
  the finding lines. The parser is a line scanner with no Markdown library: front matter, `# `, `## `
  headings, the first non-empty line of a requirement, `Mark:` lines and Removed lines.
- `crates/stapel-cli/src/spec_check.rs` (new): `working_tree(root, dir)` and `at_commit(root, commit,
  dir)` give the file list of `read`; `findings(root, dir, base) -> Vec<String>` reads the checked tree
  and the base tree and returns the finding lines.
- `crates/stapel-cli/src/lint.rs`: after the existing checks, when `config.spec_dir()` is set, prints the
  finding lines of the working tree against the base; a finding makes the exit 1 and drops the `clean`
  line.
- `crates/stapel-cli/src/check.rs`: a stage after the test runs and before the guards reads the tree at
  `HEAD` against the base, prints the finding lines and fails the check when there is one; the stage is
  skipped without `[spec]`.
- `crates/stapel-cli/src/init.rs`: when the loaded config has `[spec]`, `plan_create` of
  `<dir>/README.md` and `<dir>/glossary.md` from `crates/stapel-cli/assets/spec/README.md` and
  `crates/stapel-cli/assets/spec/glossary.md` (new): the map explains the format of a capability file and
  the sentence template; the glossary is a heading and an empty table.

### As built

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `spec_tree::no_table_no_check` |
| AC-2 | `spec_tree::bad_table_is_refused` |
| AC-3 | `spec_tree::reads_the_folder_of_dir` |
| AC-4 | `spec_tree::missing_map_and_glossary` |
| AC-5 | `spec_tree::valid_tree_passes` |
| AC-6 | `spec_tree::front_matter_faults` |
| AC-7 | `spec_tree::section_faults` |
| AC-8 | `spec_tree::sentence_faults` |
| AC-9 | `spec_tree::mark_faults` |
| AC-10 | `spec_tree::removed_line_faults` |
| AC-11 | `spec_tree::duplicate_ids` |
| AC-12 | `spec_tree::disappeared_ids` |
| AC-13 | `spec_tree::non_utf8_file` |
| AC-14 | `spec_tree::findings_of_a_broken_tree` |
| AC-15 | `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes` |
| AC-16 | `init::starter_tree` |
| AC-17 | `init::no_tree_without_spec_table` |
| AC-18 | `spec_tree_read::reads_a_capability` |
| AC-19 | `spec_tree_read::findings_carry_lines` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path. Before step 1 the branch merges
main with the close of STP-68.

1. The `[spec]` table (AC-1, AC-2; tests `spec_tree::no_table_no_check`, `spec_tree::bad_table_is_refused`):
   RED adds `crates/stapel-cli/tests/spec_tree.rs` with its fixture helpers; GREEN in
   `crates/stapel-core/src/config.rs`.
2. The reader (AC-18; test `spec_tree_read::reads_a_capability`): RED adds
   `crates/stapel-core/tests/spec_tree_read.rs` and a stub `read` in the new
   `crates/stapel-core/src/spec_tree.rs` that returns an empty tree, with `crates/stapel-core/src/lib.rs`;
   GREEN in `crates/stapel-core/src/spec_tree.rs`.
3. The folder (AC-3, AC-4, AC-5; tests `spec_tree::reads_the_folder_of_dir`,
   `spec_tree::missing_map_and_glossary`, `spec_tree::valid_tree_passes`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-cli/src/spec_check.rs` (new),
   `crates/stapel-cli/src/main.rs`, `crates/stapel-cli/src/lint.rs` and
   `crates/stapel-core/src/spec_tree.rs`.
4. Front matter and sections (AC-6, AC-7; tests `spec_tree::front_matter_faults`,
   `spec_tree::section_faults`): RED in `crates/stapel-cli/tests/spec_tree.rs`; GREEN in
   `crates/stapel-core/src/spec_tree.rs`.
5. Removed lines and partial results (AC-10, AC-19; tests `spec_tree::removed_line_faults`,
   `spec_tree_read::findings_carry_lines`): RED in `crates/stapel-cli/tests/spec_tree.rs` and
   `crates/stapel-core/tests/spec_tree_read.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
6. Sentence, mark and bytes (AC-8, AC-9, AC-13; tests `spec_tree::sentence_faults`,
   `spec_tree::mark_faults`, `spec_tree::non_utf8_file`): RED in `crates/stapel-cli/tests/spec_tree.rs`;
   GREEN in `crates/stapel-core/src/spec_tree.rs`.
7. Ids (AC-11, AC-12; tests `spec_tree::duplicate_ids`, `spec_tree::disappeared_ids`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs` and
   `crates/stapel-cli/src/spec_check.rs` (the base tree).
8. The finding lines (AC-14; test `spec_tree::findings_of_a_broken_tree`): RED adds
   `crates/stapel-cli/tests/golden/spec_findings.txt` and the test in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs` (order and
   message text).
9. The check (AC-15; tests `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes`):
   RED adds `crates/stapel-cli/tests/check_spec.rs`; GREEN in `crates/stapel-cli/src/check.rs`.
10. The starter (AC-16, AC-17; tests `init::starter_tree`, `init::no_tree_without_spec_table`): RED in
    `crates/stapel-cli/tests/init.rs`; GREEN in `crates/stapel-core/src/config.rs` (`starter_toml`),
    `crates/stapel-cli/src/init.rs` and the new `crates/stapel-cli/assets/spec/README.md` and
    `crates/stapel-cli/assets/spec/glossary.md`; the skill text `crates/stapel-cli/assets/skill.md` names
    the tree in one line, and the orchestrator runs `stapel init` for the installed skill in the same
    GREEN.

## Review

TODO

## Summary

TODO
