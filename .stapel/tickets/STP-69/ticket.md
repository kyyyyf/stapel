# STP-69 — The spec tree and its lint

## Description

Source: `docs/PLAN.md`, phase 6, item 6.1 (ledger 2026-12-16); ticket 1 of `.stapel/features/living-spec.md`
(R1, R2, R3, the form part of R4); the scenarios are in decision 0005 (`docs/decisions/0005-the-living-spec.md`).

### Frame

**Problem.** The behaviour of a project is read only from closed tickets. Phase 6 adds a tree of
capabilities and requirements under the folder docs/spec; every later ticket of phase 6 reads it,
so its format is checked first: an unreadable tree, or an id that changes or comes
back, breaks every link to it.

**Plan item:** 6.1.

**Risk tags:** `interface` (a table `[spec]` in `.stapel/stapel.toml`, new lines of `stapel lint` and
`stapel check`, new files of `stapel init`).

**Non-goals.** The later tickets of phase 6 (links, trace, delta, NFR, the tree of this repository); a
check that the map lists every capability; a check of a sentence beyond its first word; highlighting; LSP
diagnostics for tree files.

**Promise (closed list).** Tree, Capability file, Requirement, Id, Removed line and Listed file are Terms
of the Spec.

1. The tree is on when `.stapel/stapel.toml` has `[spec]`; `dir` (default: the folder docs/spec) is one or more
   folder names joined by `/`. A malformed `[spec]` is refused at load: `stapel lint` and `stapel check`
   exit 2. Without `[spec]` nothing changes.
2. The tree has `README.md` (the map) and `glossary.md` at its top; the other listed `.md` files are
   capability files, except those under `<dir>/nfr/` and `README.md` files in sub-folders.
3. A capability file: front matter with only `id`, unique among the files; one `# ` title; requirements
   `## <id> — <title>`; one `## Out of scope`; an optional last `## Removed` of Removed lines. Fenced code
   is not read. The id prefix is a convention, not checked: a moved requirement keeps its id.
4. The first sentence of a requirement starts with the word `When`, `If`, `While` or `The`; an optional
   last line `Mark: read` or `Mark: assumption`; no line means `verified`.
5. An id is unique in the tree, headings and Removed lines together.
6. Every id of the base tree, read with the `[spec]` of the base commit, is in the checked tree: a heading
   id as a heading or a Removed line, a Removed id as a Removed line.
7. `stapel lint` checks the working tree and `stapel check` the tree at `HEAD`, before its test runs; a
   finding is one line on stdout and fails both with exit 1; a clean tree gives one summary line. A
   missing folder, map or glossary and a file that is not UTF-8 are findings.
8. `stapel init` writes `[spec]` into the `stapel.toml` of a new project, and the map and the glossary
   into `dir` when `[spec]` is set and they are missing; it never overwrites them. The starter tree passes
   the lint.

Not promised: submodules and links (skipped); file names that are not UTF-8; whether a Removed `<KEY>`
exists; `[spec]` removed or `dir` changed since the base (SR1-16, deferred).

**Prior art.** OpenSpec (current specs per capability, requirement headings, deltas merged at archive),
CodeSpeak (the spec diff drives the agent), EARS (the sentence template of the criteria of this process,
`.claude/skills/stapel/SKILL.md` rule 3); STP-28 (`stapel lint`), STP-63 (`refuse_bad` of a config
table before the check), STP-49 and STP-66 (the starter files of `stapel init`).

**Size.** About 450 source and 900 test lines; 12 Plan steps. Route: full, auto (risk tag).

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
  the requirement moves; the prefix is a convention the lint does not check (SR1-10).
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
- 2026-12-16: Decision (agent, SR1-1): a valid tree gives a summary line, so that the valid-tree tests
  fail before the code; `spec_tree::no_table_no_check` is the coverage commit of step 1.
- 2026-12-16: Decision (agent, SR1-2): the message of every finding is fixed in its criterion.
- 2026-12-16: Decision (agent, SR1-3, SR1-4): the base tree is read with the `dir` of the base commit;
  its Removed ids must stay Removed lines.
- 2026-12-16: Decision (agent, SR1-6): fenced code is skipped; an unclosed fence is a finding.
- 2026-12-16: Decision (agent, SR1-7, SR1-9): files are listed through git with `-z` (tracked and
  untracked, not ignored, for the lint; blobs of `HEAD` for the check); links and submodules are skipped.
- 2026-12-16: Decision (agent, SR1-12): `stapel check` reads the tree before the copy and the test runs
  and stops at a finding, so a broken tree costs no suite run.
- 2026-12-16: Decision (agent, SR1-13): a byte order mark and a carriage return are findings, not
  normalised.
- 2026-12-16: Decision (the person): the ticket lint of this repository
  (`crates/stapel-cli/tests/ticket_drift.rs`) also reads the test files of `stapel-index`, in a commit of
  this ticket outside its steps; the closed STP-68 names `scip_read`, which the lint did not find, so it
  failed on main.
- 2026-12-17: Decision (the person): `stapel init` turns the tree on by default, as AC-19 says; the old
  tests that read the `lint`, `check` or `init` output of a new project (`plan_kinds`, `lint`,
  `radius_unnamed`, `check`, `check_history`, `init_local`, the golden files `check_report.txt` and
  `check_report_build_inputs.txt`) change in the RED of step 12 to expect the summary line and the starter
  folder.

## Spec

Terms:

- **Tree**: the folder `dir` of `[spec]` (default: the folder docs/spec): the map `README.md`, the `glossary.md` and
  the capability files.
- **Listed file**: for `stapel lint`, a file under the tree that `git ls-files --cached --others
  --exclude-standard` lists and that is a regular file on disk; at a commit, a blob of `git ls-tree -r -z`
  under the tree; symbolic links and submodules are skipped.
- **Capability file**: a listed `.md` file that is not the map, not the glossary, not a `README.md` in a
  sub-folder, and not under `<dir>/nfr/`.
- **Requirement**: a section of a capability file whose heading is `## <id> — <title>`, split at the first
  ` — `; its text runs to the next heading of level 2 outside fenced code. The checked text of a
  requirement (its first sentence and its `Mark:` line) ends at the first heading of any level, so a
  `### ` part inside a requirement is free text.
- **Id**: `<ID>-<n>`: `<ID>` an upper-case letter followed by upper-case letters or digits, `<n>` a whole
  number from 1 with no leading zero.
- **Removed line**: `- <id> — <title> — removed in <KEY>`, split at the first ` — ` and the last
  ` — removed in `; `<KEY>` is `<ID>-<n>`. Blank lines in `## Removed` are allowed.
- **Finding line**: `spec: <path>:<line>: <message>`; `<path>` relative to the top; `<line>` from 1; a
  file fault with no line of its own is at line 1, `no Out of scope` at the last line; a missing folder or
  file has `<path>: <message>`. Lines sorted by path, then line. Files are read in the order of their
  paths, so the second place of an id is the later one in that order.
- **Base tree**: the tree at the base commit of the ticket (`base_of`), with the `dir` of the
  `stapel.toml` of that commit; no base, or no `[spec]` there, gives no base tree.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN `.stapel/stapel.toml` has no `[spec]` THE `stapel lint` stdout, stderr and exit code are the same as before, also when the folder docs/spec holds a broken file. | `spec_tree::no_table_no_check` |
| AC-2 | IF `[spec]` holds an unknown key, or `dir` is not a string or is not one or more names joined by `/` (empty, absolute, a trailing `/`, `//`, a `.` or `..` name, a backslash, a first name `.git` or `.stapel`) THEN `stapel lint` exits 2, writes no `spec:` line, and for each `dir` case stderr holds `spec.dir must be a relative folder inside the repository`. | `spec_tree::bad_table_is_refused` |
| AC-3 | WHEN `[spec]` has no `dir` THE tree is the folder docs/spec, and WHEN `dir = "specs/product"` THE tree is that folder and a broken file under the folder docs/spec gives no finding. | `spec_tree::reads_the_folder_of_dir` |
| AC-4 | IF the tree folder is missing or is not a folder THEN `stapel lint` writes `spec: <dir>: no such folder`; IF the map or the glossary is missing THEN it writes `spec: <dir>/README.md: missing map` or `spec: <dir>/glossary.md: missing glossary`, in path order with the other finding lines; it exits 1. | `spec_tree::missing_map_and_glossary`, `spec_tree::missing_map_in_path_order` |
| AC-5 | WHEN the tree is valid THE `stapel lint` writes `spec: <dir>: clean, <c> capabilities, <r> requirements` and its exit code is that of the ticket checks alone; an ignored file and a file under `nfr/` are not read. | `spec_tree::valid_tree_passes` |
| AC-6 | IF the front matter is missing, not closed, has a key other than `id`, has a bad `<ID>`, or repeats the `id` of an earlier file THEN `stapel lint` writes `no front matter`, `front matter not closed`, `unknown front matter key <key>`, `bad capability id <value>` or `capability id <ID> also in <path>` at its line, and exits 1. | `spec_tree::front_matter_faults` |
| AC-7 | IF a capability file has no `# ` title, a second title, or a title after a level-2 heading THEN `stapel lint` writes `no title`, `second title` or `title after a section` at its line and exits 1. | `spec_tree::title_faults` |
| AC-8 | IF a level-2 heading is not a requirement, `## Out of scope` or `## Removed`, a requirement heading has a bad id or no ` — <title>`, or a requirement comes after `## Out of scope` THEN `stapel lint` writes `unknown section <heading text>`, `bad requirement heading` or `requirement after Out of scope` at the heading, and exits 1. | `spec_tree::section_faults` |
| AC-9 | IF `## Out of scope` is missing or twice, `## Removed` is twice, or a section follows `## Removed` THEN `stapel lint` writes `no Out of scope`, `second Out of scope`, `second Removed` or `section after Removed` and exits 1. | `spec_tree::order_faults` |
| AC-10 | IF a non-blank line of `## Removed` is not a Removed line THEN `stapel lint` writes `bad removed line` at it and exits 1. | `spec_tree::removed_line_faults` |
| AC-11 | WHEN a requirement holds fenced code (three or more backticks or tildes) THE lines inside it give no finding, and only a line of the same character, at least as long as the opening marker and with nothing after it, closes the fence; IF a fence is not closed THEN `stapel lint` writes `fence not closed` at its first line and exits 1. | `spec_tree::fenced_code`, `spec_tree::longer_fence` |
| AC-12 | IF a requirement has no text besides a `Mark:` line, or its first word is not exactly `When`, `If`, `While` or `The` THEN `stapel lint` writes `requirement has no text` or `first sentence must start with When, If, While or The` at the heading and exits 1. | `spec_tree::sentence_faults` |
| AC-13 | IF a line starts with `Mark:` or `mark:` and is not `Mark: read` or `Mark: assumption`, or is a second mark, or is not the last line of the requirement text THEN `stapel lint` writes `bad mark`, `second mark` or `mark not on the last line` at it and exits 1. | `spec_tree::mark_faults` |
| AC-14 | IF a tree file is not UTF-8, starts with a byte order mark, or holds a carriage return THEN `stapel lint` writes `not UTF-8`, `byte order mark` or `carriage return` (at the first such line) for it, reads no more of it, checks the other files, and exits 1; the map and the glossary are tree files too. | `spec_tree::bytes_faults`, `spec_tree::map_and_glossary_bytes` |
| AC-15 | IF one id is in two places of the tree (headings, Removed lines, or both) THEN `stapel lint` writes `id <id> also at <path>:<line>` at the second place, naming the first, and exits 1. | `spec_tree::duplicate_ids` |
| AC-16 | IF a heading id of the base tree is in the checked tree neither as a heading nor as a Removed line, or a Removed id of the base tree is not a Removed line THEN `stapel lint` writes `id <id> disappeared since the base` or `removed id <id> left Removed since the base`, at the path and line of the base tree, and exits 1; an id moved to another file, to `## Removed` or with a renamed file gives no finding, while a checked file is not read for a fault of its own (bytes, front matter), no base id gives such a finding, also when the file was renamed, and the base is read with the `dir` of its own `stapel.toml`. | `spec_tree::disappeared_ids`, `spec_tree::unreadable_file_keeps_its_ids`, `spec_tree::renamed_unreadable_file` |
| AC-17 | WHEN the tree has a fault of each kind in three files THE stdout of `stapel lint` equals the golden file `spec_findings.txt`. | `spec_tree::findings_of_a_broken_tree` |
| AC-18 | WHEN the tree at the checked commit (`HEAD`, or the last commit of a closed ticket), read with the `[spec]` of that commit, has a finding (an id that disappeared since the base tree of the ticket included) THE `stapel check` writes its finding lines on stdout, runs no test, and exits 1, also when the working tree holds the fix or another `[spec]`; WHEN it is valid THE check writes the summary line of AC-5 (a file with a non-ASCII name counted) and goes on as before; IF `[spec]` at the checked commit is malformed THEN it exits 2, and any other content of that `stapel.toml` is not read. | `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes`, `check_spec::config_at_the_checked_commit`, `check_spec::closed_ticket_reads_its_last_commit`, `check_spec::only_spec_of_the_checked_commit`, `check_spec::disappeared_id_fails_the_check` |
| AC-19 | WHEN `stapel init` runs with no `.stapel/stapel.toml` THE new file holds `[spec]` with `dir = "docs/spec"`, the files README.md and glossary.md of the folder docs/spec are written, a second run leaves edited copies of both unchanged, and `stapel lint` on the result writes the summary line with 0 capabilities; in local mode the printed checklist commits the tree folder too. | `init::starter_tree`, `init_local::checklist_commits_the_tree` |
| AC-20 | WHEN `stapel init` runs with an existing `stapel.toml` THE map and the glossary are written into `dir` if `[spec]` is set and they are missing, nothing is written and no `[spec]` is added if it is not set, and nothing is written if `[spec]` is malformed. | `init::tree_of_an_existing_config` |
| AC-21 | WHEN `stapel_core::spec_tree::read` reads a valid tree THE result names each capability file with its path and id, and each requirement with its id, title and line. | `spec_tree_read::reads_a_capability` |
| AC-22 | WHEN `stapel_core::spec_tree::read` reads a tree with faults THE result holds each finding with its path, line and message, and the requirements of the files that could be read. | `spec_tree_read::findings_carry_lines` |
| AC-23 | WHEN `stapel_core::spec_tree::read` reads a requirement with a `Mark:` line and a `## Removed` section THE result gives the mark of each requirement (verified without a line) and each Removed line with its id, title, key and line. | `spec_tree_read::reads_marks_and_removed` |

## Test plan

Test files: `crates/stapel-cli/tests/spec_tree.rs` (with the golden file `spec_findings.txt` in
`crates/stapel-cli/tests/golden/`), `crates/stapel-cli/tests/check_spec.rs`,
`crates/stapel-cli/tests/init.rs`, and `crates/stapel-core/tests/spec_tree_read.rs`, which calls
`stapel_core::spec_tree::read`. The fixtures are temporary git repositories with a ticket, as in
`lint.rs`; `check_spec.rs` uses the fake cargo of `tests/common`. Light tests through `stapel cargo` with
`-j 4` and `--test-threads=4`: in `stapel-cli` the targets `spec_tree`, `check_spec`, `init` and `lint`, in
`stapel-core` the target `spec_tree_read`; before each GREEN also `ticket_drift` (the ticket lint) and
`fixtures` (the private-data test); step 10 also `init_process`. `spec_tree::no_table_no_check` passes
before any code: it is the coverage commit of step 1.

| Category | Cases | Tests |
|---|---|---|
| No table | a broken file x.md in the folder docs/spec and no `[spec]`: output and exit equal to a run without the folder | `spec_tree::no_table_no_check` |
| Bad table | an unknown key; `dir` an integer, `""`, `/abs`, `a/`, `a//b`, `.`, `./a`, `a/../b`, `a\b`, `.git/x`, `.stapel`; exit 2, no `spec:` line | `spec_tree::bad_table_is_refused` |
| Folder | default: the folder docs/spec; `dir = "specs/product"` with a broken file left in the folder docs/spec | `spec_tree::reads_the_folder_of_dir` |
| Missing | no folder; the folder is a file; no `README.md`; no `glossary.md` | `spec_tree::missing_map_and_glossary` |
| Valid | two depths; an area `README.md`; `nfr/x.md` broken; an ignored broken `.md`; an untracked valid file counted; Removed with a blank line; both marks; `###` inside a requirement; a path with a space; the summary line | `spec_tree::valid_tree_passes` |
| Front matter | none in an empty file; not closed; `status: x`; `id: export`, `id: 1A`, `id:` empty; two files with `id: EXPORT` | `spec_tree::front_matter_faults` |
| Title | none; two; a title after a requirement | `spec_tree::title_faults` |
| Sections | `## Notes`; `## EXPORT-01 — x`, `## EXPORT-0 — x`, `## EXPORT-3`, `## EXPORT-3 - x`, `## EXPORT-3 — x ` (trailing space kept in the title); a requirement after Out of scope; a title with ` — ` inside | `spec_tree::section_faults` |
| Order | no Out of scope; two; two Removed; a section after Removed; Removed before Out of scope | `spec_tree::order_faults` |
| Removed lines | no `— removed in`; a bad key `stp-3`; a bad id; free text; a blank line (no finding) | `spec_tree::removed_line_faults` |
| Fences | a fence with `# x`, `## A-1 — y`, `Mark: read` and `---` (no finding); a tilde fence; a fence not closed | `spec_tree::fenced_code` |
| Sentence | `Export writes …`; `when …`; `Then …`; `Theory …`; an empty requirement; only `Mark: read`; a requirement starting with a list | `spec_tree::sentence_faults` |
| Mark | `Mark: done`; `Mark:read`; `mark: read`; two marks; `Mark: read` followed by text | `spec_tree::mark_faults` |
| Bytes | an invalid byte; a byte order mark; `\r\n` line ends; each next to a broken valid file | `spec_tree::bytes_faults` |
| Duplicates | two headings in one file; in two files; a heading equal to a Removed line; two Removed lines | `spec_tree::duplicate_ids` |
| Disappeared | an id deleted; renumbered; moved to another file; moved to Removed; a whole file deleted; a file renamed; a Removed line deleted; a removed id back as a heading; `dir` changed with the files moved (no finding); no `[spec]` at the base (no finding) | `spec_tree::disappeared_ids` |
| Golden | a fault of each kind in three files | `spec_tree::findings_of_a_broken_tree` |
| Check | a finding committed and fixed only in the working tree: exit 1, the line, no test run; a valid tree with a Cyrillic file name: the summary line and the run as before; a malformed `[spec]`: exit 2 | `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes` |
| Init | a new project: the `[spec]` lines, both files, a second run over edited files, the lint on the result | `init::starter_tree` |
| Init, existing config | `[spec]` set and no files: written; no `[spec]`: nothing; a malformed `[spec]`: nothing written | `init::tree_of_an_existing_config` |
| Order of missing files (fix XR1-3) | no `glossary.md` and a fault in `a.md`; no `README.md` and a fault in `API.md`: path order | `spec_tree::missing_map_in_path_order` |
| Long fences (fix XR1-2) | four backticks closed by three (still open), by ```` ```rust ```` (still open), by four (closed); a heading inside stays text | `spec_tree::longer_fence` |
| Map bytes (fix XR1-4) | `README.md` with `\r\n`; `glossary.md` with an invalid byte | `spec_tree::map_and_glossary_bytes` |
| Unreadable file (fix CR1-2) | a base file with two ids, checked with a carriage return; with a front matter fault: only the file's own finding | `spec_tree::unreadable_file_keeps_its_ids` |
| Checked commit (fix CR1-1) | `[spec]` at `HEAD` with a broken tree, removed or `dir` changed in the working tree: the finding stays; `[spec]` only in the working tree: no spec line | `check_spec::config_at_the_checked_commit` |
| Closed ticket (fix XR1-5) | a closed ticket and a later commit with a broken tree file: the tree of its last commit, no finding | `check_spec::closed_ticket_reads_its_last_commit` |
| Local checklist (fix XR1-1) | `stapel init` in local mode: the printed `git add` line names the tree folder; following the checklist leaves `git status` clean | `init_local::checklist_commits_the_tree` |
| Only `[spec]` at the commit (fix XR2-1) | a closed ticket whose last `stapel.toml` holds a key today's stapel refuses and no `[spec]`: the check goes on; a malformed `[spec]` only at the checked commit, valid in the working tree: exit 2 | `check_spec::only_spec_of_the_checked_commit` |
| Renamed unreadable file (fix XR2-2) | a base `a.md` with two ids renamed to `b.md` with a carriage return: only the carriage return line | `spec_tree::renamed_unreadable_file` |
| Disappeared id in the check (fix XRM-1) | a base tree with `## A-1 — …` and a `HEAD` without it: the line `spec: <path>:<line>: id A-1 disappeared since the base`, exit 1, no test run | `check_spec::disappeared_id_fails_the_check` |
| Library | a valid capability; a broken tree; marks and Removed lines | `spec_tree_read::reads_a_capability`, `spec_tree_read::findings_carry_lines`, `spec_tree_read::reads_marks_and_removed` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `spec_tree_read::reads_a_capability`, `spec_tree_read::findings_carry_lines`, `spec_tree_read::reads_marks_and_removed` |
| system | example | `spec_tree::no_table_no_check`, `spec_tree::bad_table_is_refused`, `spec_tree::reads_the_folder_of_dir`, `spec_tree::missing_map_and_glossary`, `spec_tree::valid_tree_passes`, `spec_tree::front_matter_faults`, `spec_tree::title_faults`, `spec_tree::section_faults`, `spec_tree::order_faults`, `spec_tree::removed_line_faults`, `spec_tree::fenced_code`, `spec_tree::sentence_faults`, `spec_tree::mark_faults`, `spec_tree::bytes_faults`, `spec_tree::duplicate_ids`, `spec_tree::disappeared_ids`, `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes`, `init::starter_tree`, `init::tree_of_an_existing_config`, `spec_tree::missing_map_in_path_order`, `spec_tree::longer_fence`, `spec_tree::map_and_glossary_bytes`, `spec_tree::unreadable_file_keeps_its_ids`, `check_spec::config_at_the_checked_commit`, `check_spec::closed_ticket_reads_its_last_commit`, `init_local::checklist_commits_the_tree`, `check_spec::only_spec_of_the_checked_commit`, `spec_tree::renamed_unreadable_file`, `check_spec::disappeared_id_fails_the_check` |
| system | golden | `spec_tree::findings_of_a_broken_tree` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `[spec] dir` | string | one name / any depth | absent: the folder docs/spec; `""`: exit 2 | each form of AC-2: exit 2 | names joined by one `/` | `spec_tree::bad_table_is_refused`, `spec_tree::reads_the_folder_of_dir` |
| capability file | Markdown, UTF-8 | front matter, title, Out of scope / not bounded | an empty file: `no front matter` | each fault of AC-6 to AC-14 | headings byte for byte; `—` is U+2014 | `spec_tree::front_matter_faults`, `spec_tree::section_faults`, `spec_tree::bytes_faults` |
| id | `<ID>-<n>` | `A-1` / any length | — | lower case, leading zero, `0`, no prefix | exact text | `spec_tree::section_faults`, `spec_tree::duplicate_ids` |
| `Mark:` line | `read` or `assumption` | — | no line: verified | AC-13 | exact text | `spec_tree::mark_faults` |
| Removed line | `- <id> — <title> — removed in <KEY>` | — | an empty section: no finding | another form | exact text | `spec_tree::removed_line_faults` |
| `KEY` of `stapel lint` | ticket key | as STP-28 | the ticket of the branch | as STP-28 | — | `spec_tree::valid_tree_passes` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | no tree or no `[spec]` at the base commit | no disappeared finding | `spec_tree::disappeared_ids` |
| git | the ticket has no base commit | no disappeared finding | not promised |
| git | history shape: merge commits, rebased history | the base of `base_of` as today | not promised |
| git | shallow clone | refused as today by `stapel lint` (exit 2) | not promised |
| git | object format SHA-256 | read through git as any blob | not promised |
| git | detached HEAD; linked worktrees | as today for `stapel lint` and `stapel check` | not promised |
| git | submodules and symbolic links in the tree | skipped | not promised |
| git | dirty tree: the fix only in the working tree | `stapel lint` reads it; `stapel check` reads `HEAD` | `check_spec::tree_finding_fails_the_check` |
| git | untracked files; ignored files | untracked read by `stapel lint`; ignored not read | `spec_tree::valid_tree_passes` |
| git | a capability file renamed | ids compared, not paths | `spec_tree::disappeared_ids` |
| git | paths with spaces or non-ASCII characters | `-z` output, read as any path | `spec_tree::valid_tree_passes`, `check_spec::valid_tree_passes` |
| git | file names that are not UTF-8 | not promised | not promised |
| git | configuration: `core.quotePath`, `GIT_*` environment | `-z` output ignores `core.quotePath`; the rest not promised | not promised |
| os | case-insensitive file system: a committed `readme.md` | the name git lists is used, so lint and check agree: `missing map` | not promised |
| os | a tree file that cannot be read (permissions) | a finding line `cannot read` | not promised |

**Review Focus:** a fence opened with four backticks and closed with three (not closed: a finding,
`spec_tree::longer_fence`); a heading `##X-1 — t` with no space (an unknown text line, not a section; not
promised); a tracked file deleted from the working tree (not listed on disk: skipped; not promised).

**Author self-check.** Done on 2026-12-16, again after spec review round 1: each promise item maps to a
criterion (1: AC-1, AC-2; 2: AC-3, AC-4, AC-5; 3: AC-6 to AC-11; 4: AC-12, AC-13; 5: AC-15; 6: AC-16;
7: AC-4, AC-5, AC-14, AC-17, AC-18; 8: AC-19, AC-20); AC-21 to AC-23 fix the library of the later tickets.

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
- F-4: `stapel check` refuses a bad config before any run (`refuse_bad_target`, `suites::refuse_bad`)
  and runs its stages in a copy at `HEAD` (`crates/stapel-cli/src/check.rs`, STP-41, STP-54, STP-63).
- F-5: `git ls-tree -r -z <commit> -- <dir>` gives mode, type and path of each entry without quoting;
  mode 120000 is a symbolic link and 160000 a submodule. `git ls-files -z --cached --others
  --exclude-standard -- <dir>` lists the tracked and the untracked, not ignored files of the working tree.

### Shape

- `crates/stapel-core/src/config.rs`: `pub spec: Option<Spec>`, `Spec { dir: Option<toml::Value> }`
  with `deny_unknown_fields`; `validate` gives `spec.dir must be a relative folder inside the repository`
  for every malformed `dir`; a method `spec_dir(&self) -> Option<String>` (`None` without `[spec]`,
  the folder docs/spec by default). `starter_toml` gets `[spec]` and `dir = "docs/spec"`, with no comment
  line (a comment there breaks the uncommenting of the `[check]` starter).
- `crates/stapel-core/src/spec_tree.rs` (new, public): `read(files: &[(String, Vec<u8>)], dir: &str) ->
  Tree`, where the caller gives the path and the bytes of each listed file in path order, so that the
  same code reads the working tree, `HEAD` and the base; `Tree { capabilities: Vec<Capability>, findings:
  Vec<Finding>, unread: Vec<String> }` (`unread`: the capability files not read for a fault of their own), `Capability { path, id, requirements: Vec<Requirement>, removed: Vec<Removed> }`,
  `Requirement { id, title, line, mark: Mark }`, `Mark { Verified, Read, Assumption }`, `Removed { id,
  title, key, line }`, `Finding { path, line: Option<usize>, message }`; `disappeared(base: &Tree, now:
  &Tree) -> Vec<Finding>`; `lines(findings) -> Vec<String>` sorts and formats the finding lines;
  `summary(dir, tree) -> String`. The parser is a line scanner with no Markdown library; it tracks fenced
  code and skips its lines.
- `crates/stapel-cli/src/spec_check.rs` (new): `working_tree(root, dir)` and `files_at(root, commit,
  dir)` list the files of F-5 and read their bytes, skipping links, submodules and files missing on disk;
  `findings(root, dir, base)` reads the working tree and `findings_at(root, dir, commit, base)` a commit,
  each against the base tree, the base with the `dir` of the `stapel.toml` at the base commit, and return
  the finding lines or the summary line; `dir_at(root, commit)` reads the `[spec]` of the `stapel.toml` at
  a commit.
- `crates/stapel-cli/src/lint.rs`: after the existing checks, when `config.spec_dir()` is set, prints the
  lines of the working tree against the base; a finding makes the exit 1 and drops the `clean` line.
- `crates/stapel-cli/src/check.rs`: a stage before the copy and the test runs reads the tree at `HEAD`
  against the base, prints the lines, and on a finding ends the check with exit 1 and no test run; the
  stage is skipped without `[spec]`.
- `crates/stapel-cli/src/init.rs`: when the loaded config has `[spec]`, `plan_create` of
  `<dir>/README.md` and `<dir>/glossary.md` from `crates/stapel-cli/assets/spec/README.md` and
  `crates/stapel-cli/assets/spec/glossary.md` (new): the map explains the format of a capability file and
  the sentence template; the glossary is a heading and an empty table. A malformed `[spec]` fails the load
  before any write.

### As built

- Front matter: a front matter with no `id` key gives `bad capability id ` with an empty value at line 1;
  a file with a front matter fault or a byte fault is not read as a capability; a file with a title
  fault keeps its requirements.
- Sections: a bad requirement heading is a level-2 heading whose first word looks like `<PREFIX>-…`; any
  other unknown level-2 heading is `unknown section`; a requirement after `## Out of scope` is kept and
  flagged; after `## Removed` every level-2 heading gives `section after Removed`, a second `## Removed`
  gives `second Removed`. `no Out of scope` stands at the last line of the file.
- Removed and fences: every non-blank line in `## Removed` that is not a Removed line is `bad removed
  line`, a `### ` line too; a fence closes only on a bare marker of its own character at least as long as the opening one, and
  a closing line with trailing spaces does not close it; an opening line may carry an info string; a
  fence is seen only at column 0; an open fence is reported
  once, at its first line.
- Sentence and mark: the first word is the first token of the first non-blank line that is not a `Mark:`
  line, matched exactly (`When,` fails); each mark line gives at most one finding, in the order `bad
  mark`, `second mark`, `mark not on the last line`.
- Bytes: one byte finding per capability file, in the order not UTF-8, byte order mark, carriage return,
  at the line of the first bad byte (a byte order mark at line 1); the map and the glossary get the
  byte check too (fix step 17).
- Ids: a repeated id is reported at the later place (path, then line) and names the first; an unreadable
  `stapel.toml` at the base, or a base folder with no files, gives no finding; the base reads regular
  blobs only; while a checked file is not read for a fault of its own, no base id gives a disappeared
  finding, also after a rename (fix steps 15 and 20): one unread file holds back every disappeared
  finding of the tree, and the check comes back once the file is fixed.
- Lines: `spec_tree::lines` sorts by path, line number and message; a finding with no line comes first in
  its path. The golden file holds every kind that a tree without a base gives, except `no title`, `no Out
  of scope` and a capability id in two files, which cannot stand with the others in three files;
  `title_faults`, `section_faults` and `front_matter_faults` cover them.
- Check: `stapel check` reads the tree at `HEAD` after `--history` and before the dirty-tree refusal and
  the lock; `[spec]` and the tree come from the checked commit, the last commit for a closed ticket (fix
  step 13), and of its `stapel.toml` only `[spec]` is read (fix step 19); a commit with no `stapel.toml`
  counts as no `[spec]`; a folder with no file at that commit gives `no
  such folder`; the spec lines are printed also without `[check]`. `spec_check` reads a commit with
  `git ls-tree -z` and `git cat-file`.
- Init: the starter `[spec]` table has no comment line; the starter map and glossary say `None yet.`.

## Proof

| Criterion | Test |
|---|---|
| AC-1 | `spec_tree::no_table_no_check` |
| AC-2 | `spec_tree::bad_table_is_refused` |
| AC-3 | `spec_tree::reads_the_folder_of_dir` |
| AC-4 | `spec_tree::missing_map_and_glossary`, `spec_tree::missing_map_in_path_order` |
| AC-5 | `spec_tree::valid_tree_passes` |
| AC-6 | `spec_tree::front_matter_faults` |
| AC-7 | `spec_tree::title_faults` |
| AC-8 | `spec_tree::section_faults` |
| AC-9 | `spec_tree::order_faults` |
| AC-10 | `spec_tree::removed_line_faults` |
| AC-11 | `spec_tree::fenced_code`, `spec_tree::longer_fence` |
| AC-12 | `spec_tree::sentence_faults` |
| AC-13 | `spec_tree::mark_faults` |
| AC-14 | `spec_tree::bytes_faults`, `spec_tree::map_and_glossary_bytes` |
| AC-15 | `spec_tree::duplicate_ids` |
| AC-16 | `spec_tree::disappeared_ids`, `spec_tree::unreadable_file_keeps_its_ids`, `spec_tree::renamed_unreadable_file` |
| AC-17 | `spec_tree::findings_of_a_broken_tree` |
| AC-18 | `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes`, `check_spec::config_at_the_checked_commit`, `check_spec::closed_ticket_reads_its_last_commit`, `check_spec::only_spec_of_the_checked_commit`, `check_spec::disappeared_id_fails_the_check` |
| AC-19 | `init::starter_tree`, `init_local::checklist_commits_the_tree` |
| AC-20 | `init::tree_of_an_existing_config` |
| AC-21 | `spec_tree_read::reads_a_capability` |
| AC-22 | `spec_tree_read::findings_carry_lines` |
| AC-23 | `spec_tree_read::reads_marks_and_removed` |

## Plan

Route: full (tag `interface`), auto. Each step names its files by path. Before step 1 the branch merges
main with the close of STP-68.

1. The `[spec]` table (AC-2; test `spec_tree::bad_table_is_refused`): RED adds
   `crates/stapel-cli/tests/spec_tree.rs` with its fixture helpers; GREEN in
   `crates/stapel-core/src/config.rs`. After the GREEN, a coverage commit `step 1 coverage:` adds only
   the test function `spec_tree::no_table_no_check` (AC-1), which passes before any code.
2. The reader (AC-21; test `spec_tree_read::reads_a_capability`): RED adds
   `crates/stapel-core/tests/spec_tree_read.rs` only (it fails to compile before the module exists);
   GREEN adds `crates/stapel-core/src/spec_tree.rs` and `crates/stapel-core/src/lib.rs`, and reads ids,
   titles and lines only.
3. The folder (AC-3, AC-4, AC-5; tests `spec_tree::reads_the_folder_of_dir`,
   `spec_tree::missing_map_and_glossary`, `spec_tree::valid_tree_passes`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-cli/src/spec_check.rs` (new),
   `crates/stapel-cli/src/main.rs`, `crates/stapel-cli/src/lint.rs` and
   `crates/stapel-core/src/spec_tree.rs`.
4. Front matter and title (AC-6, AC-7, AC-22; tests `spec_tree::front_matter_faults`,
   `spec_tree::title_faults`, `spec_tree_read::findings_carry_lines`): RED in
   `crates/stapel-cli/tests/spec_tree.rs` and `crates/stapel-core/tests/spec_tree_read.rs`; GREEN in
   `crates/stapel-core/src/spec_tree.rs`.
5. Sections (AC-8, AC-9; tests `spec_tree::section_faults`, `spec_tree::order_faults`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
6. Removed lines and fences (AC-10, AC-11; tests `spec_tree::removed_line_faults`, `spec_tree::fenced_code`):
   RED in `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
7. Sentence and mark (AC-12, AC-13; tests `spec_tree::sentence_faults`, `spec_tree::mark_faults`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
8. Bytes and the library marks (AC-14, AC-23; tests `spec_tree::bytes_faults`,
   `spec_tree_read::reads_marks_and_removed`): RED in `crates/stapel-cli/tests/spec_tree.rs` and
   `crates/stapel-core/tests/spec_tree_read.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
9. Ids (AC-15, AC-16; tests `spec_tree::duplicate_ids`, `spec_tree::disappeared_ids`): RED in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs` and
   `crates/stapel-cli/src/spec_check.rs` (the base tree with its own `dir`).
10. The finding lines (AC-17; test `spec_tree::findings_of_a_broken_tree`): RED adds
   `crates/stapel-cli/tests/golden/spec_findings.txt` and the test in
   `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs` (the order of
   the lines).
11. The check (AC-18; tests `check_spec::tree_finding_fails_the_check`, `check_spec::valid_tree_passes`):
   RED adds `crates/stapel-cli/tests/check_spec.rs`; GREEN in `crates/stapel-cli/src/check.rs`.
12. The starter (AC-19, AC-20; tests `init::starter_tree`, `init::tree_of_an_existing_config`): RED in
    `crates/stapel-cli/tests/init.rs`, with the old tests of the Decision of 2026-12-17 and the helper
    `replace_spec_table` in `crates/stapel-cli/tests/common/mod.rs`; GREEN in `crates/stapel-core/src/config.rs` (`starter_toml`),
    `crates/stapel-cli/src/init.rs` and the new `crates/stapel-cli/assets/spec/README.md` and
    `crates/stapel-cli/assets/spec/glossary.md`; the skill text `crates/stapel-cli/assets/skill.md` names
    the tree in one line, and the orchestrator runs `stapel init` for the installed skill in the same
    GREEN.
13. Fix CR1-1, XR1-5, the checked commit (AC-18; tests `check_spec::config_at_the_checked_commit`,
    `check_spec::closed_ticket_reads_its_last_commit`): RED in `crates/stapel-cli/tests/check_spec.rs`;
    GREEN in `crates/stapel-cli/src/check.rs` and `crates/stapel-cli/src/spec_check.rs`.
14. Fix XR1-1, the local checklist (AC-19; test `init_local::checklist_commits_the_tree`): RED in
    `crates/stapel-cli/tests/init_local.rs`; GREEN in `crates/stapel-cli/src/init.rs`.
15. Fix CR1-2, an unreadable file keeps its ids (AC-16; test `spec_tree::unreadable_file_keeps_its_ids`):
    RED in `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
16. Fix XR1-2, long fences (AC-11; test `spec_tree::longer_fence`): RED in
    `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
17. Fix XR1-4, bytes of the map and the glossary (AC-14; test `spec_tree::map_and_glossary_bytes`): RED in
    `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
18. Fix XR1-3, drift-1, the order of missing files (AC-4; test `spec_tree::missing_map_in_path_order`): RED
    in `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-cli/src/spec_check.rs`.
19. Fix XR2-1, only `[spec]` of the checked commit (AC-18; test `check_spec::only_spec_of_the_checked_commit`):
    RED in `crates/stapel-cli/tests/check_spec.rs`; GREEN in `crates/stapel-cli/src/spec_check.rs` and
    `crates/stapel-core/src/config.rs` (`Config::spec_dir_of` reads only the `[spec]` table of a text).
20. Fix XR2-2, a renamed unreadable file (AC-16; test `spec_tree::renamed_unreadable_file`): RED in
    `crates/stapel-cli/tests/spec_tree.rs`; GREEN in `crates/stapel-core/src/spec_tree.rs`.
21. Fix XRM-1, a disappeared id fails the check (AC-18; test `check_spec::disappeared_id_fails_the_check`):
    a coverage commit in `crates/stapel-cli/tests/check_spec.rs`; no code changes.

## Review

Reviewers: spec review round 1 (external); code review rounds 1, 2 and 3 (stapel-reviewer,
stapel-external-reviewer on Opus, stapel-drift on the whole ticket; the drift review of the tag
`interface` ran as a reviewer of each round). Round 1 gave fix steps 13 to 18 (CR1-1, XR1-5, XR1-1,
CR1-2, XR1-2, XR1-4, XR1-3, drift-1); round 2 gave fix steps 19 and 20 (XR2-1, XR2-2) and the Design
edit of drift2-1; round 3 found no HIGH or MEDIUM finding, and its XR3-3 is a Design text edit.

The first full check after step 12 failed: the starter `[spec]` of `stapel init` changed the output of
old tests in 8 files. The person chose to keep the tree on by default (Decision of 2026-12-17), and the
old tests changed in the RED of step 12.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | external | 0 | 10 | 6 | 0 | defer 1, patch 15 |
| code-review | 1 | drift, external, reviewer | 1 | 6 | 5 | 0 | defer 4, patch 8 |
| code-review | 2 | drift, external, reviewer | 0 | 2 | 5 | 0 | defer 4, patch 3 |
| code-review | 3 | drift, external, reviewer | 0 | 0 | 8 | 0 | defer 6, no-change 1, patch 1 |
| code-review | merge | external | 0 | 1 | 2 | 0 | defer 2, patch 1 |
| code-review | merge:5ea867b1 | external | 0 | 0 | 1 | 0 | defer 1 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | 941cc38 | 2026-12-18T09:33:45Z | cached 20 |
<!-- stapel:review:end -->

## Summary

A repository with `[spec]` in `.stapel/stapel.toml` keeps a tree of capability files under `dir`
(default docs/spec): a map, a glossary and one file per capability with requirements `## <ID>-<n> —
<title>`, `## Out of scope` and `## Removed`. `stapel lint` checks the format of the working tree and the
ids against the base; `stapel check` checks the tree of the checked commit before any test runs;
`stapel init` writes the starter tree, on by default, and its local checklist commits it. The library
`stapel_core::spec_tree` reads the tree for the later tickets of phase 6.

For the person to decide at the close or in a later ticket:

- SR1-16 (deferred, outside): a finding when `[spec]` is removed or `dir` changed since the base.
- Fences and Markdown edges: a fence indented by 1 to 3 spaces is not seen, a closing marker with
  trailing spaces does not close it, and fenced lines are left out of the requirement text (cr2-2,
  cr2-3, XR2-L, drift-3).
- `[spec]` reading edges: a TOML syntax error elsewhere in the `stapel.toml` of the checked commit exits 2
  (XR3-1, CR3-2); a `[spec]` broken only in the working tree exits 2 (drift3-1, XR2-L); `dir` as a file
  at a commit gives `missing map` instead of `no such folder` (drift3-2, CR1-3); `dir` is not quoted in
  the local checklist and accepts git pathspec characters (cr2-1, XR1-L, XR2-L).
- One unreadable file holds back every disappeared finding of the tree until it is fixed (XR3-2, CR3-1).
- Other LOW findings of round 1: a bad mark followed by a valid mark gives `second mark` (drift-2); a
  second Out of scope after Removed gives only `section after Removed` (drift-3); the LOW group XR1-L
  (empty Removed title, empty front matter key, `.MD` files, PLAN.md item 6.1 text, lint exit 2 after
  ticket findings).
- Merge round: in shared mode only the local checklist says to commit the starter tree, so committing
  `.stapel` alone makes `stapel lint` pass and `stapel check` exit 1 with `no such folder` (XRM-2); the
  line of `capability id <ID> also in <path>` misses a front matter line written `id : X` (XRM-3); the
  removed-id message and a base with another `dir` are tested in `stapel lint` only, not in
  `stapel check` (XRM2-1). XRM-1 was fixed by step 21.
- Agent decisions of 2026-12-16 in Decisions (SR1 choices), open to overrule.
