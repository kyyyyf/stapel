# STP-72 — The spec delta on the page and at the close

## Description

Source: `docs/PLAN.md`, phase 6, item 6.4, its first part: ticket 4 of `.stapel/features/living-spec.md`
(R10, R11), taken in parallel with STP-71 before the rest of item 6.3 (ledger 2026-12-21). The second part
of 6.4 (ticket 5: the delta in the spec review and the cascade, R12 and R21) comes after the trace.

### Frame

**Problem.** STP-69 made the spec tree, but no ticket changes it: a ticket cannot say which
requirements it adds, changes or removes, the page does not show the change of the system, and the close
does not write it. The later tickets of phase 6 need the delta, its merge and the hashes it records.

**Plan item:** 6.4.

**Risk tags:** `interface` (the form of `### Spec delta`, a first part of `page.md`, lint findings, close
refusals), `data` (the close writes the tree files and `.stapel/spec-hashes.jsonl`).

**Non-goals.** The spec review of the delta and the cascade (R12, R21); a lint demand that a criterion
names each delta requirement; hand edits of the tree (6.5); moving or reordering requirements; changing
an existing capability's title, id, map line or Out of scope; the architecture document (6.7); a delta
in a closed ticket; `stapel check` reading the delta beyond the ids of item 7.

**Promise (closed list).** It holds only when the open ticket's Description has `### Spec delta`;
otherwise lint, page, ok, next and close behave as before. Without `[spec]` the subsection is a finding
of item 2 and nothing else applies.

1. Form. Blocks under `####` headings: `New capability <ID> — <path> — <title>` (text: its Out of
   scope), `ADDED <id> — <title>` and `MODIFIED <id> — <title>` (text: the requirement text),
   `REMOVED <id>` (no text).
2. Lint. One `spec:` finding, exit 1, for: a second or a near-miss `### Spec delta`; an unknown block
   form; an id or a path in two blocks; a MODIFIED or
   REMOVED id that is no requirement of the tree; an ADDED id that is taken or whose prefix names no
   capability; a New capability whose id or path is taken or outside the tree, or a tree with no map;
   a merged tree with a new tree finding; a delta without `[spec]`.
3. Page. The delta is the first part of `page.md`: the touched requirements as they will read after the
   close, with the changed lines marked.
4. Confirmation. The ok of the Description refuses a delta with a finding and records the hash of each
   requirement the delta modifies or removes; while one reads differently, the Description waits again
   and `stapel next` says so.
5. Close. The close merges the delta into the tree (a new capability file and its map line; ADDED after
   the last requirement; MODIFIED in place; REMOVED as a Removed line) and writes the hashes of the
   added and modified requirements into `.stapel/spec-hashes.jsonl`, one line per id, sorted.
6. Close refusals and writes. The close exits with an error and writes nothing on a finding of item 2,
   a changed or unrecorded touched requirement, or a bad line of the hashes file; the error names it and
   the command to run. It writes the tree and the hashes file through temporary files and renames before
   the ledger and `state.json`; a failed write puts the written files back, so the close can run again.
7. Links. The link rules of STP-71 in `stapel lint` and `stapel check` take the ADDED ids of the open
   ticket's Delta as known and its REMOVED ids as removed by the ticket.

Not promised: two open tickets whose deltas touch one requirement (the second close refuses by item 6);
a crash between two renames of the close; the wait of item 4 in `stapel status`, the inbox and the LSP.

**Prior art.** STP-69 (the tree), STP-71 (the links, merged before the build), STP-32 (the page), STP-17,
STP-2; OpenSpec (deltas merged at archive); `docs/decisions/0005-the-living-spec.md` scenario B.

**Size.** About 560 source and 1000 test lines; 11 Plan steps. Route: full, auto (risk tags).

<!-- stapel:places:begin -->
- places: 11 indexed, 0 unknown, 1 new, 1 not indexed
- new: crates/stapel-core/src/spec_delta.rs
- place: crates/stapel-core/src/lib.rs
- place: crates/stapel-core/src/spec_tree.rs
- place: crates/stapel-core/src/page.rs
- place: crates/stapel-core/src/confirm.rs
- place: crates/stapel-core/src/next.rs
- place: crates/stapel-core/src/state.rs
- place: crates/stapel-cli/src/ok.rs
- place: crates/stapel-cli/src/next.rs
- place: crates/stapel-cli/src/close.rs
- place: crates/stapel-cli/src/lint.rs
- place: crates/stapel-cli/src/spec_check.rs
- place: crates/stapel-cli/assets/skill.md
- radius: 47 dependent, 1 unit, 9 test, 90 system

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
system crates/stapel-cli/tests/check_spec.rs
system crates/stapel-cli/tests/check_target_change.rs
system crates/stapel-cli/tests/check_times.rs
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
```
- left out: 107 of 147 lines
<!-- stapel:places:end -->

### Decisions

- 2026-12-21: Decision (the person): the first part of item 6.4 is taken as STP-72 in parallel with
  STP-71, before the trace (ledger).
- 2026-12-21: Decision (the person): the delta is a subsection `### Spec delta` of the Description,
  confirmed with the Frame; no new section in `stapel.toml`.
- 2026-12-21: Decision (the person): the hashes of merged requirements are kept in the tracked file
  `.stapel/spec-hashes.jsonl`, one line per requirement, sorted by id; this answers the open question of
  `.stapel/features/living-spec.md` for R11 (R13 and R5 read the same file).
- 2026-12-21: Decision (the person): the close refuses only when a requirement that the delta modifies or
  removes changed, or an added id is taken; other edits of the same file do not block it (with the
  refusals of a broken delta and a bad hashes line, SR1-12).
- 2026-12-21: Decision (the person): the delta may add a new capability file in this ticket.
- 2026-12-21: Decision (the person, SR1-6): the close writes each file through a temporary file and a
  rename before the ledger and `state.json`, and a failed write puts back the files already written
  (AC-18, SR2-1, SR2-2).
- 2026-12-21: Decision (agent, SR1-1, SR1-2): `stapel next` learns the stale ids from the CLI and adds
  one fact to the confirmation facts of core `next.rs`; `stage::freshness` stays as it is; the tree is
  listed by a copy of `spec_check::working_tree` in `spec_delta.rs`, so STP-71's files are not touched.
- 2026-12-21: Decision (agent, SR1-3, SR1-8): `stapel ok` refuses a Delta with a finding (AC-16), so the
  Base record holds every touched requirement; the close also refuses a touched id not in it.
- 2026-12-21: Decision (agent, SR1-4): merged tree findings are compared with the current ones by path
  and by message with every `:<digits>` removed.
- 2026-12-21: Decision (agent, SR1-5): a New capability path is checked against the file system, not
  the git list, and the close creates that file only when none is there.
- 2026-12-21: Decision (agent, SR1-7, SR1-9): a heading inside a code fence does not end a block or the
  Delta; the Delta may stand after `### Decisions`; a second or a near-miss `### Spec delta` is a
  finding (AC-15).
- 2026-12-21: Decision (agent, SR1-10, SR1-11, SR1-15): ADDED to a capability with no requirement goes
  before its first level-2 heading; a missing map is a lint finding; a missing `## Capabilities` is made;
  folders are made; the new capability is a criterion of its own (AC-17); the close sorts the whole
  Hashes file.
- 2026-12-21: Decision (agent, SR1-12, SR1-14): every close refusal names a command; the Delta
  refusal names the first finding; the key of a Removed line is `<removing KEY>`.
- 2026-12-21: Decision (agent, SR2-1, SR2-2): a failed write of the close puts back the files it
  already wrote, so a second close runs; the ledger stays an append, before `state.json` as before.
- 2026-12-21: Decision (agent, SR2-3): every New capability path is checked just before the first write,
  and the file is made by a link of its temporary file, which never replaces a file.
- 2026-12-21: Decision (agent, SR2-4 to SR2-7): a duplicate path has its own message; the Hashes file is
  sorted by the bytes of the id; a Delta with no block is a finding, and no Hashes file is made when no
  requirement is added or modified; the write failure test blocks a folder with a regular file, which
  also holds for root.
- 2026-12-22: Decision (agent, DEP-1): with STP-71 merged, the link rules take the ADDED ids of the
  Delta as Known ids and its REMOVED ids as Removed ids of the ticket, in lint and in check at the
  commit, whether or not the Delta has a finding; the verified rule and AC-6 judge the current tree
  (AC-19); `stapel check` reads only these ids of the Delta.
- 2026-12-22: Decision (agent, DEP-2): the fixtures of this ticket give no link finding of STP-71 unless
  a test means one: their criteria tables have a Req column and their requirements are marked `read`.
- 2026-12-22: Decision (agent, build of step 4): `spec_delta::touched_ids` passed before its code,
  because the faults of step 3 already give AC-3; it moves to the coverage commit of step 4.
- 2026-12-22: Decision (agent, build of step 4): one Delta cannot hold the AC-6 finding with the
  others, since AC-6 needs a Delta with no other finding; AC-13 compares two lint runs joined by `---`.
- 2026-12-22: Decision (agent, build of step 9): the close checks the Base record only when the latest
  Description confirmation has one (`spec_base`); a confirmation without it (an older `stapel ok`) is
  not refused; `<first Delta finding>` is the message without its `ticket.md` location.
- 2026-12-22: Decision (agent, build of step 6): a REMOVED requirement deleted by hand breaks the Delta
  (AC-3); `stapel next` names `write-page` as AC-9 says, but once the page is written it names
  `confirm`, whose ok refuses (AC-16). Step 12: while the Delta has a finding, `stapel next` names
  `write-section` of the Description with the fact of AC-16 (this changes AC-16). Fix step 15 (XR1-3)
  applies it also with a stale base, so that case gives the AC-16 fact, not the AC-9 fact (XR2-1).

## Spec

Terms (Tree, Id, Capability id, Requirement, Removed line and Map are the Terms of STP-69):

- **Delta**: the lines of the Description section of the open ticket from the first line
  `### Spec delta` outside code fences to the next heading of level 3 or less outside code fences; it may
  stand anywhere in the Description, also after `### Decisions`. Lines before its first block are
  ignored.
- **Block**: a line of the Delta outside code fences that starts with `#### ` (its **heading**) and the
  lines after it up to the next heading outside code fences; a heading line inside a fence of the text
  belongs to the text. Its **text** is those lines without leading and trailing blank lines.
- **Block forms**: `#### New capability <ID> — <path> — <title>` (`<ID>` a capability id, `<path>` a
  path from the repository root, the text the Out of scope text); `#### ADDED <id> — <title>`;
  `#### MODIFIED <id> — <title>` (the text in both: the requirement text after the heading); and
  `#### REMOVED <id>` (no text). `<id>` is an Id; `<title>` is not empty; the separator is ` — `.
- **Requirement text**: in a capability file, the heading line `## <id> — <title>` and the lines after it
  up to the next heading outside code fences, without trailing blank lines. Its **hash** is
  `section_hash` of that text (`sha256:` and 64 hex digits).
- **Merged tree**: the files of the tree after the merge of AC-10 and AC-17, computed in memory.
- **Touched requirement**: the id of a MODIFIED or REMOVED block. **Base record**: the field `spec_base`
  of the latest confirmation of the Description, an object from each touched requirement to its hash
  at that `stapel ok`.
- **Hashes file**: `.stapel/spec-hashes.jsonl`. A **hash line** is a JSON object with exactly the string
  fields `id`, `hash` and `ticket`, `{"id":"<id>","hash":"<hash>","ticket":"<KEY>"}`; every line of the
  file is a hash line, no id twice, sorted by the bytes of the id.
- **Delta finding**: a line `spec: .stapel/tickets/<KEY>/ticket.md:<line>: <message>`, `<line>` the line
  of the block heading in `ticket.md`, sorted with the tree findings of STP-69. `<removing KEY>` is the
  key of a Removed line.

| № | Criterion | Test |
|---|---|---|
| AC-1 | WHEN the open ticket has no Delta THE stdout, stderr, exit code and written files of `stapel lint`, `stapel page`, `stapel ok`, `stapel next` and `stapel close` are the same as before, with and without `[spec]`. | `spec_delta::no_delta_as_before` |
| AC-2 | IF the Delta has a heading `#### ` of no Block form THEN `stapel lint` writes the Delta finding `bad delta block: <heading>` and exits 1; IF one id or one capability id is in two blocks THEN it writes `<id> is in two delta blocks`, and for one path `<path> is in two delta blocks`, at the second and exits 1. | `spec_delta::block_form` |
| AC-3 | IF the id of a MODIFIED or REMOVED block is not a requirement heading of the tree THEN `stapel lint` writes `<KIND> <id>: no such requirement`, or for a Removed id `<KIND> <id>: removed in <removing KEY>`, `<KIND>` being `MODIFIED` or `REMOVED`, and exits 1. | `spec_delta::touched_ids` |
| AC-4 | IF the id of an ADDED block is a requirement heading or a Removed id of the tree THEN `stapel lint` writes `ADDED <id>: id taken at <path>:<line>`; IF its prefix is the id of no capability of the tree and of no New capability block THEN it writes `ADDED <id>: no capability <prefix>`; it exits 1. | `spec_delta::added_ids` |
| AC-5 | IF a New capability block names a capability id of the tree, a path where the file system has a file or a folder (also an ignored one, compared as the file system compares names), a path that is not a capability file of the tree folder (STP-69), or the tree has no map THEN `stapel lint` writes `new capability <ID>: id taken in <path>`, `new capability <ID>: <path> exists`, `new capability <ID>: <path> is not a capability file of <dir>` or `new capability <ID>: no map <dir>/README.md` and exits 1. | `spec_delta::new_capability` |
| AC-6 | IF the Delta has no finding of AC-2 to AC-5 and AC-15 and the Merged tree has a tree finding that the current tree has not, compared by path and by message with every `:<digits>` removed THEN `stapel lint` writes `merged tree: <path>:<line>: <message>` at the line `### Spec delta` for each and exits 1. | `spec_delta::merged_tree_faults` |
| AC-7 | WHEN the Description waits for a confirmation and has a clean Delta THE `page.md` has the part `## Spec delta` before `## Frame`: in a `diff` fence, for each touched capability file in Delta order the line `  <path>` and, for each of its blocks, ADDED and New capability lines marked `+ `, a REMOVED requirement text marked `- ` and its Removed line `+ `, a MODIFIED requirement as a line diff with kept lines `  `; the Frame and Decisions parts hold no Delta line; with a Delta finding the part holds only `  the spec delta has findings; run stapel lint <KEY>`. | `spec_delta::page_shows_the_delta` |
| AC-8 | WHEN `stapel ok` confirms the Description of a ticket with a clean Delta THE confirmation in `state.json` has the Base record with every touched requirement; WHEN the Delta has no MODIFIED or REMOVED block THE record is an empty object. | `spec_delta::ok_records_the_base` |
| AC-9 | WHEN a requirement of the Base record has another hash in the working tree, or is no longer a requirement heading THE Description waits: `stapel next` gives the fact `description: requirement <id> changed since confirmed` and names `write-page`, `stapel ok` confirms it again, and the new confirmation records the new hash; when the Delta also has a finding (a REMOVED requirement deleted by hand), `stapel next` gives the fact and the action of AC-16 instead. | `spec_delta::changed_base_waits` |
| AC-10 | WHEN `stapel close` runs on a ticket with a clean Delta whose Base record matches the tree THE capability files hold the Merged tree: ADDED requirements after the last requirement of their capability, or before its first level-2 heading when it has none, in Delta order; MODIFIED replaces the requirement text in place; REMOVED deletes it and adds `- <id> — <title> — removed in <KEY>` to the end of `## Removed`, which is made at the end of the file when missing; the files equal the golden file `close_delta.txt`. | `close_delta::close_merges_the_delta` |
| AC-11 | WHEN the close of AC-10 runs THE Hashes file has a hash line for each ADDED and MODIFIED id with the hash of its new requirement text and the key, in place of an earlier line of that id, no line of a REMOVED id, every other line with its text as it was, and all lines sorted by the bytes of the id; the file is made when missing and the Delta adds or modifies a requirement. | `close_delta::close_writes_the_hashes` |
| AC-12 | IF the Delta has a finding, the latest confirmation of the Description has a Base record and a touched requirement differs from it or is not in it, or the Hashes file has a line that is not a hash line THEN `stapel close` exits 1 with `stapel: close needs a clean spec delta: <first Delta finding>; run stapel lint <KEY>`, `stapel: close: requirement <id> changed since the spec delta was confirmed; run stapel page <KEY> and stapel ok <KEY>` or `stapel: .stapel/spec-hashes.jsonl:<n>: not a hash line; fix or remove the line`, and writes nothing. | `close_delta::close_refusals` |
| AC-13 | WHEN the open ticket has a Delta with a fault of each kind of AC-2 to AC-5 and AC-15, and then a Delta with a fault of AC-6 THE stdouts of the two `stapel lint` runs, joined by a line `---`, equal the golden file `spec_delta.txt`. | `spec_delta::findings_of_broken_deltas` |
| AC-14 | WHEN `stapel_core::spec_delta` reads a Description text and the files of a tree THE result gives each block with its kind, id, title, path, text and line, the faults of AC-2 to AC-5 and AC-15, the hash of a requirement text, the stale ids of AC-9, and the Merged tree as path and text of each changed file. | `spec_delta_read::reads_and_merges` |
| AC-15 | IF the Description has a second `### Spec delta` THEN `stapel lint` writes `second spec delta` at it; IF it has a level-3 heading that equals `Spec delta` when case and blanks are ignored and is not `### Spec delta` THEN `bad spec delta heading: <heading>`; IF the Delta has no block THEN `spec delta has no block`; IF the Delta is in a project without `[spec]` THEN `spec delta needs [spec] in .stapel/stapel.toml`, both at the line `### Spec delta`; each exits 1. | `spec_delta::delta_placement` |
| AC-16 | IF the Delta has a finding THEN `stapel ok` of the ticket or of the section `description` exits 1 with `stapel: the spec delta of <KEY> has findings; run stapel lint <KEY>` and records no confirmation; while the Description waits, `stapel next` gives the fact `description: the spec delta has findings; run stapel lint <KEY>` and names `write-section` of the Description, also when the page is fresh. | `spec_delta::ok_refuses_a_broken_delta` |
| AC-17 | WHEN the close of AC-10 merges a New capability THE file is made, with its folders, as `---`, `id: <ID>`, `---`, a blank line, `# <title>`, its ADDED requirements, `## Out of scope` and its text, by a link of its temporary file that fails when the path exists; its line `` - `<path in the tree folder>` — <title> `` ends `## Capabilities` of the map, replaces a line `None yet.`, and the section is made at the end of the map when missing; the files equal the golden file `close_capability.txt`; IF a file is at a New capability path before the first write THEN `stapel: close: <path> exists` and nothing is written. | `close_delta::close_adds_a_capability` |
| AC-18 | WHEN the close writes THE each tree file and the Hashes file goes to a temporary file in its folder and is renamed over its path (a New capability as AC-17 says), the tree files first, the Hashes file next, then the ledger is appended and `state.json` saved as before; IF a write of the tree or the Hashes file fails THEN the close puts back each file it already wrote (the old text, or removes a new file), exits 1 with `stapel: close: cannot write <path>: <error>; nothing changed`, and a new `stapel close` can run. | `close_delta::close_write_failure` |
| AC-19 | WHEN the open ticket has a Delta THE link rules of STP-71 in `stapel lint`, and in `stapel check` at the checked commit, take each ADDED id as a Known id and each REMOVED id as a Removed id with the key of the ticket: a Req cell or a mark that names an ADDED id gives no finding; one that names a REMOVED id gives `AC-<n>: requirement <id> removed in <KEY>` or `mark names requirement <id> removed in <KEY>`; the verified rule judges the current tree. | `spec_delta::delta_ids_in_links`, `check_spec::delta_ids_at_the_commit` |

## Test plan

Test files: `crates/stapel-cli/tests/spec_delta.rs` (with the golden files `spec_delta.txt` and
`page_delta.md` in `crates/stapel-cli/tests/golden/`), `crates/stapel-cli/tests/close_delta.rs` (with
`close_delta.txt` and `close_capability.txt`) and `crates/stapel-core/tests/spec_delta_read.rs`. The
fixtures are temporary git repositories with `[spec]`, a tree of two capabilities and an open ticket with
a Delta, as in `spec_tree.rs`; `stapel ok` and `stapel close` run with the person's shell (no
`CLAUDECODE`). Light tests through `stapel cargo` with `-j 4` and `--test-threads=4`: in `stapel-cli` the
targets `spec_delta`, `close_delta`, `spec_tree`, `lint`, `page`, `ok`, `ok_page`, `ok_all`, `close`,
`close_ledger`, `next`, `flow`, `spec_links` and `check_spec`, in `stapel-core` the target `spec_delta_read`; before each GREEN also
`ticket_drift` (the ticket lint) and `fixtures` (the private-data test); the commit of the skill line also
`init_process`. Coverage tests, which pass before their code: `spec_delta::touched_ids` and
`spec_delta::findings_of_broken_deltas` (after step 4) and `spec_delta::no_delta_as_before` (after step 11). The fixture tickets have a Req
column in their criteria tables and the fixture requirements have `Mark: read`, so the link rules of
STP-71 give no finding unless a test means one (DEP-2).

| Category | Cases | Tests |
|---|---|---|
| No delta | no `[spec]` and no Delta; `[spec]` and no Delta; a `#### ADDED` heading outside `### Spec delta`; a Delta under Spec, not Description: output, exit and files as before for lint, page, ok, next and close | `spec_delta::no_delta_as_before` |
| Form | `#### ADDED A-1` with no title; `#### ADDED A-1 - t` (hyphen); `#### Added A-1 — t`; `#### REMOVED A-1 — t`; `#### MODIFIED a-1 — t`; `#### New capability A — docs/spec/a.md` (no title); one id in an ADDED and a REMOVED block; two New capability blocks with one path, and with one id; a `#### ` line in a code fence of a block text (part of the text, no finding); a text line `#### x` outside a fence (`bad delta block`) | `spec_delta::block_form` |
| Placement | two `### Spec delta`; `### Spec Delta`; `###  Spec delta`; `### spec delta`; `### Spec delta ` with a trailing blank (no finding); a description section of another title (read); a Delta after `### Decisions` (read); a Delta with no block; a Delta without `[spec]` | `spec_delta::delta_placement` |
| Touched | MODIFIED and REMOVED of an unknown id; of a Removed id (`removed in <removing KEY>`); of a capability id only | `spec_delta::touched_ids` |
| Added | an id that is a heading; a Removed id (exact `id taken at <path>:<line>` of the Removed line); prefix of no capability; prefix of a New capability block of the Delta (no finding) | `spec_delta::added_ids` |
| New capability | a taken capability id; `<repo>/docs/spec/x/../aaa.md`, `<repo>/docs/spec/./b.md` and an absolute path (not a capability file); a path that exists; an ignored file at the path; a folder at the path; `<repo>/docs/spec/A.md` beside `<repo>/docs/spec/a.md` on a case-insensitive file system (exists); `<repo>/docs/other/a.md`; `<repo>/docs/spec/README.md`; `<repo>/docs/spec/nfr/a.md`; `<repo>/docs/spec/a.txt`; a tree with no map | `spec_delta::new_capability` |
| Merged tree | an ADDED text of four sentences; an ADDED text that starts with `Then`; an ADDED with no text; a MODIFIED with a bad `Mark:` line; a tree that already has a duplicate id finding and a MODIFIED one line longer above it (not repeated) | `spec_delta::merged_tree_faults` |
| Page | a Delta with one block of each kind over two capabilities and a New capability; a Delta with backticks in a text (longer fence); a MODIFIED that changes only the title; the Frame and Decisions parts without the Delta lines, also with the Delta after Decisions; a Delta with a finding (the one line) | `spec_delta::page_shows_the_delta` |
| Base | a Delta with MODIFIED and REMOVED: both hashes; ADDED only: an empty object | `spec_delta::ok_records_the_base` |
| Ok refusal | `stapel ok KEY` and `stapel ok description` with a Delta finding: exit 1, `state.json` as before; `stapel next` before and after `stapel page`: `write-section`, never `confirm` | `spec_delta::ok_refuses_a_broken_delta` |
| Stale base | a MODIFIED requirement edited after the ok; a REMOVED requirement deleted by hand (`write-section` before and after `stapel page`); another requirement of the same file edited (no wait); the ok again records the new hash | `spec_delta::changed_base_waits` |
| Merge | each requirement block kind; two ADDED in one capability (Delta order); ADDED to a capability with `## Removed`; ADDED to a capability with no requirement; REMOVED in a capability with and without `## Removed`; a requirement text with a fenced `# x` line | `close_delta::close_merges_the_delta` |
| New file | a New capability at `<repo>/docs/spec/sub/c.md` (folder made); a map with `None yet.`; a map with lines; a map with no `## Capabilities`; a file put at the path after the lint (refused: `stapel: close: <path> exists`, nothing written) | `close_delta::close_adds_a_capability` |
| Hashes | no file; a Delta of REMOVED only and no file (no file made); `A-10` before `A-2` (byte order); a file with lines of other ids; a line of a MODIFIED id (replaced); a line of a REMOVED id (dropped); lines out of order (sorted) | `close_delta::close_writes_the_hashes` |
| Refusals | a Delta finding; a Delta without `[spec]` (its AC-15 finding in the message); a Base record differing from the tree; a touched id not in the Base record; a Hashes file line `{"id":1}`; a line that is not JSON; a blank line; an extra field; a duplicate id: each exit 1, nothing written | `close_delta::close_refusals` |
| Write failure | a Delta that modifies `<repo>/docs/spec/a.md` and adds a New capability `<repo>/docs/spec/sub/c.md` where `<repo>/docs/spec/sub` is a regular file (the folder cannot be made, also for root): exit 1, `a.md` as before, no Hashes file, `state.json` and the ledger as before; a second close after `sub` is removed succeeds | `close_delta::close_write_failure` |
| Delta ids | a Req cell and a mark that name an ADDED id (no finding); a Req cell and a mark that name a REMOVED id (`removed in <KEY>` of the open ticket); an ADDED id with no `Mark:` line and no test (no verified finding before the close); a Delta with a form finding (its ids still count); `stapel check` at a commit whose open ticket has such a Delta (no link finding) | `spec_delta::delta_ids_in_links`, `check_spec::delta_ids_at_the_commit` |
| Golden | a fault of each kind of AC-2 to AC-6 and AC-15 in one Delta | `spec_delta::findings_of_broken_deltas` |
| Library | a Description with five blocks; a tree of two files; a stale base; the merge result; a New capability file marked new; `create_new` with a file at the path (refused, file kept) | `spec_delta_read::reads_and_merges` |

### Kinds

| Level | Technique | Tests |
|---|---|---|
| library-api | example | `spec_delta_read::reads_and_merges` |
| system | example | `spec_delta::no_delta_as_before`, `spec_delta::block_form`, `spec_delta::delta_placement`, `spec_delta::touched_ids`, `spec_delta::added_ids`, `spec_delta::new_capability`, `spec_delta::merged_tree_faults`, `spec_delta::ok_records_the_base`, `spec_delta::ok_refuses_a_broken_delta`, `spec_delta::changed_base_waits`, `close_delta::close_writes_the_hashes`, `close_delta::close_refusals`, `close_delta::close_write_failure`, `spec_delta::delta_ids_in_links`, `check_spec::delta_ids_at_the_commit` |
| system | golden | `spec_delta::findings_of_broken_deltas`, `spec_delta::page_shows_the_delta`, `close_delta::close_merges_the_delta`, `close_delta::close_adds_a_capability` |

### Inputs

| Input | Type | Smallest / largest | Empty | Invalid | Precision | Test |
|---|---|---|---|---|---|---|
| `### Spec delta` heading | one level-3 heading of the Description | — / one | none: AC-1 | a second one; a near-miss heading | exact text | `spec_delta::delta_placement` |
| block heading | one of the four Block forms | one block / not bounded | `#### ` alone: `bad delta block` | each form of the Form row | exact text; ` — ` with spaces | `spec_delta::block_form` |
| block text | requirement text, or Out of scope text | one sentence / not bounded | ADDED or MODIFIED with no text: a merged tree finding | the faults of the Merged tree row | lines as written; fences kept | `spec_delta::merged_tree_faults` |
| New capability path | path from the repository root | `<dir>/<name>.md` / not bounded | no path: `bad delta block` | each path of the New capability row | exact bytes; exists as the file system compares | `spec_delta::new_capability` |
| Hashes file line | hash line | — | no file: made at the close | not JSON, a missing, extra or non-string field, a blank line, a duplicate id: `not a hash line` | exact text | `close_delta::close_refusals` |
| `KEY` of lint, page, ok and close | ticket key | as STP-28 and STP-17 | the ticket of the branch | as before | — | `spec_delta::no_delta_as_before` |

### External states

| System | Dimension | Handling | Test |
|---|---|---|---|
| git | dirty tree: an edit of the tree not committed | lint, page, ok, next and close read the working tree | `spec_delta::changed_base_waits` |
| git | untracked tree files | read as STP-69 reads them | `spec_delta::touched_ids` |
| git | ignored files at a New capability path | the file system is asked, not git | `spec_delta::new_capability` |
| git | the close commit | the close writes files; the orchestrator commits them with `state.json` | not promised |
| git | history shape, shallow clone, SHA-256, detached HEAD, worktrees | the delta reads no history | not promised |
| git | a tree path with spaces or non-ASCII characters | read as STP-69; New capability path as written | not promised |
| os | a tree file that is not UTF-8 or has CR | a tree finding of STP-69, so a merged tree finding | `spec_delta::merged_tree_faults` |
| os | a case-insensitive file system: a New capability path that differs only in case | exists; the close creates only a new file | `spec_delta::new_capability` |
| os | a write of the close that fails | AC-18: the files already written are put back | `close_delta::close_write_failure` |
| os | a crash between two renames; a failure of the put-back | the files renamed before it stay; `state.json` is not written | not promised |
| claude-code | the close through the permission dialog (grant) | as before; the grant is consumed before the writes | `close_delta::close_merges_the_delta` |

**Review Focus:** a MODIFIED that changes only the title (`spec_delta::page_shows_the_delta`); two open
tickets whose Deltas add the same id (the second close refuses by AC-4; not promised beyond it); a Delta
block in an HTML comment (read as a block; not promised); a Delta lint in a project whose tree folder
is missing (the STP-69 finding `no such folder`; not promised); the cost of reading the tree for each
`prepare_waiting` of a ticket with a Delta (read only when the Description has a Delta; not promised).

**Author self-check.** Done on 2026-12-21, again after spec review round 1 and on 2026-12-22 after the
merge of STP-71: each promise item maps to criteria (1: AC-2, AC-14, AC-15; 2: AC-2 to AC-6, AC-13,
AC-15; 3: AC-7; 4: AC-8, AC-9, AC-16; 5: AC-10, AC-11, AC-17; 6: AC-12, AC-18; 7: AC-19; the condition on
the Delta: AC-1).

## Design

### Facts

- F-1: `spec_tree::read` (`crates/stapel-core/src/spec_tree.rs`) reads the files of a tree into
  capabilities with requirement headings (id, title, line, mark) and Removed lines, and gives the tree
  findings; `spec_tree::lines` formats them as `spec: <path>[:<line>]: <message>` (STP-69).
- F-2: `stapel lint` prints the lines of `spec_check::findings` (`crates/stapel-cli/src/spec_check.rs`)
  when `config.spec_dir()` is set; a finding makes the exit 1 (`crates/stapel-cli/src/lint.rs`, `run`);
  `spec_check::working_tree` lists the tree files with git.
- F-3: `confirm::prepare_waiting` (`crates/stapel-core/src/confirm.rs`) gives the sections without a
  fresh confirmation; `stapel page`, `stapel ok KEY`, the dialog facts of `stapel ok` and the
  `page_fresh` fact of `stapel next` read it, and `page::page_text` builds the page from it.
- F-4: `stage::freshness` (`crates/stapel-core/src/stage.rs`) judges a confirmation from the sections
  alone, with no root; the guard and the build permit read it, so a tree edit must not change it.
- F-5: `next::decide` (`crates/stapel-core/src/next.rs`) names `write-page` or `confirm` only when its
  `confirm_facts`, built from `stage::freshness`, are not empty; `page_fresh` only picks between them.
  The CLI `crates/stapel-cli/src/next.rs` gathers the facts.
- F-6: `page::split_description` splits a Description into the Frame part and the Decisions part; the
  marks of the page are `+ `, `- ` and `  `, and `diff_lines` gives a line diff (STP-32).
- F-7: `Confirmation` (`crates/stapel-core/src/state.rs`) keeps unknown fields in `extra`, and `ok.rs`
  builds it in `confirmation`.
- F-8: `stapel close` (`crates/stapel-cli/src/close.rs`) checks its refusals, builds the ledger records,
  consumes the grant, appends the ledger and saves `state.json`; it commits nothing.
- F-9: STP-71 (merged) judges the links in `spec_check::link_findings`
  (`crates/stapel-cli/src/spec_check.rs`) with `Tree::known` and `Tree::removed_key`, for `stapel lint`
  through `findings` and for `stapel check` through `findings_at`, which reads the open ticket's text at
  the commit; this ticket keeps its code in a new module and adds only calls to those files.

### Shape

- `crates/stapel-core/src/spec_delta.rs` (new): `read(description) -> Delta` (blocks and form faults,
  AC-2, AC-15), `faults(&Delta, &Tree, dir, exists)` (AC-3 to AC-5; `exists` asks the file system),
  `merge(&Delta, files, dir, key)` (the changed files, AC-10, AC-17), `requirement_text` and
  `requirement_hash`, `stale(&Delta, base, files)` (the ids of AC-9), `hashes_text(old, merged, &Delta,
  key)` (AC-11, with the hash line check of AC-12), and `working_files(root, dir)`, the git file list of
  the tree as `spec_check::working_tree` gives it (a copy, so that STP-71's file is not touched).
- `crates/stapel-cli/src/lint.rs`: after the tree findings, the Delta findings of the open ticket and the
  merged tree findings (AC-6), compared with the current tree findings by path and by message with
  `:<digits>` removed.
- `crates/stapel-cli/src/spec_check.rs`: `link_findings` takes the ADDED ids of the ticket text's Delta
  as known and its REMOVED ids as removed with the ticket's key (AC-19), for lint and check alike.
- `crates/stapel-core/src/confirm.rs`: `prepare` reads the tree only when the Description has a Delta
  and keeps on `Prepared` the Delta findings, the Base record to write and the lines of the page part;
  `prepare_waiting` counts the Description as waiting when `spec_delta::stale` is not empty (AC-9).
- `crates/stapel-core/src/next.rs`: the facts get the stale ids from the CLI `next.rs`, and `decide`
  adds `description: requirement <id> changed since confirmed` to `confirm_facts` (AC-9); `status`, the
  inbox and the LSP do not show the wait (not promised).
- `crates/stapel-core/src/page.rs`: `page_text` writes the part `## Spec delta` first from `Prepared`;
  `split_description` leaves the Delta out of the Frame and Decisions parts (AC-7).
- `crates/stapel-cli/src/ok.rs`: refuses a Delta with findings (AC-16); `confirmation` writes
  `spec_base` into `extra` (AC-8).
- `crates/stapel-cli/src/close.rs`: after the existing refusals and before the grant, the refusals of
  AC-12; it computes every new text first, then writes each file through a temporary file and a rename
  in the order of AC-18, a New capability file with create-new (AC-17).
- `crates/stapel-cli/assets/skill.md`: one line in the `close` item, in a commit of its own before code
  review with `stapel init`: the close writes the merged tree and the Hashes file; commit them with
  `state.json` in the close commit.

### As built

- `spec_delta.rs` gives `read`, `faults`, `merge`, `requirement_text`, `requirement_hash`, `stale`,
  `working_files`, `page_lines`, `has_findings` and `first_finding` (the first fault in line order, else
  the first new merged tree finding), `base_of`, `stale_ids`, `close_writes` (the merged files and the
  sorted hash lines, with the refusals of AC-12 and the New capability pre-check of AC-17) and
  `link_ids` (AC-19). The merged tree comparison is in `has_findings` and again in `lint.rs`
  (`merged_findings`, `without_lines`).
- `lint.rs` `delta_lines` sorts the Delta findings into the tree findings by path, line and message
  (`finding_key`) and drops the clean summary line when a Delta finding exists.
- The page shows a New capability as its whole new file in `+ ` lines, then its ADDED blocks; the map is
  not shown; blank lines keep their two-character mark. The terminal page and the dialog summary of
  `stapel ok` do not show the Delta (AC-7 names `page.md`).
- `close.rs` `put` makes a new file by a hard link of its temporary file; `apply_writes` keeps an undo
  entry only after a write succeeded, and `restore` puts the files back on a failed tree, Hashes,
  ledger or `state.json` write. The hard link race after the pre-check has no test of its own.
- `spec_check.rs` `link_findings` takes the key of the open ticket from the folder of its path; a
  REMOVED id, still in the working tree, is judged removed before known.

## Proof

| Criterion | Tests |
|---|---|
| AC-1 | `spec_delta::no_delta_as_before` |
| AC-2 | `spec_delta::block_form` |
| AC-3 | `spec_delta::touched_ids` |
| AC-4 | `spec_delta::added_ids` |
| AC-5 | `spec_delta::new_capability` |
| AC-6 | `spec_delta::merged_tree_faults` |
| AC-7 | `spec_delta::page_shows_the_delta` |
| AC-8 | `spec_delta::ok_records_the_base` |
| AC-9 | `spec_delta::changed_base_waits` |
| AC-10 | `close_delta::close_merges_the_delta` |
| AC-11 | `close_delta::close_writes_the_hashes` |
| AC-12 | `close_delta::close_refusals` |
| AC-13 | `spec_delta::findings_of_broken_deltas` |
| AC-14 | `spec_delta_read::reads_and_merges` |
| AC-15 | `spec_delta::delta_placement` |
| AC-16 | `spec_delta::ok_refuses_a_broken_delta` |
| AC-17 | `close_delta::close_adds_a_capability` |
| AC-18 | `close_delta::close_write_failure` |
| AC-19 | `spec_delta::delta_ids_in_links`, `check_spec::delta_ids_at_the_commit` |

## Plan

Route: full (tags `interface`, `data`), auto. Each step names its files by path.

1. The library (AC-14; test `spec_delta_read::reads_and_merges`): RED adds
   `crates/stapel-core/tests/spec_delta_read.rs` only; GREEN adds `crates/stapel-core/src/spec_delta.rs`
   and `crates/stapel-core/src/lib.rs`.
2. Form and placement (AC-2, AC-15; tests `spec_delta::block_form`,
   `spec_delta::delta_placement`): RED adds
   `crates/stapel-cli/tests/spec_delta.rs` with its fixture helpers; GREEN in
   `crates/stapel-cli/src/lint.rs` and `crates/stapel-core/src/spec_delta.rs`.
3. Added ids and New capability (AC-4, AC-5; tests `spec_delta::added_ids`,
   `spec_delta::new_capability`): RED in `crates/stapel-cli/tests/spec_delta.rs`; GREEN in
   `crates/stapel-cli/src/lint.rs` and `crates/stapel-core/src/spec_delta.rs`.
4. Touched ids and the merged tree (AC-3, AC-6; tests `spec_delta::merged_tree_faults`,
   `spec_delta::touched_ids`): RED in `crates/stapel-cli/tests/spec_delta.rs` adds
   `spec_delta::merged_tree_faults`; GREEN in `crates/stapel-cli/src/lint.rs` and
   `crates/stapel-core/src/spec_delta.rs`. After the GREEN, a coverage commit `step 4 coverage:` adds only
   the test functions `spec_delta::touched_ids` (AC-3) and
   `spec_delta::findings_of_broken_deltas` with the golden file
   `crates/stapel-cli/tests/golden/spec_delta.txt` (AC-13).
5. The page (AC-7; test `spec_delta::page_shows_the_delta`): RED in
   `crates/stapel-cli/tests/spec_delta.rs` with the golden file
   `crates/stapel-cli/tests/golden/page_delta.md`; GREEN in `crates/stapel-core/src/confirm.rs`,
   `crates/stapel-core/src/page.rs` and `crates/stapel-core/src/spec_delta.rs` (`working_files`).
6. The Base record (AC-8, AC-9, AC-16; tests `spec_delta::ok_records_the_base`,
   `spec_delta::changed_base_waits`, `spec_delta::ok_refuses_a_broken_delta`): RED in
   `crates/stapel-cli/tests/spec_delta.rs`; GREEN in `crates/stapel-cli/src/ok.rs`,
   `crates/stapel-core/src/confirm.rs`, `crates/stapel-core/src/next.rs`, `crates/stapel-cli/src/next.rs`
   and `crates/stapel-core/src/spec_delta.rs`.
7. The merge of the close (AC-10, AC-11; tests `close_delta::close_merges_the_delta`,
   `close_delta::close_writes_the_hashes`): RED adds `crates/stapel-cli/tests/close_delta.rs` with the
   golden file `crates/stapel-cli/tests/golden/close_delta.txt`; GREEN in `crates/stapel-cli/src/close.rs`
   and `crates/stapel-core/src/spec_delta.rs`.
8. The new capability of the close (AC-17; test `close_delta::close_adds_a_capability`): RED in
   `crates/stapel-cli/tests/close_delta.rs` with the golden file
   `crates/stapel-cli/tests/golden/close_capability.txt`; GREEN in `crates/stapel-cli/src/close.rs` and
   `crates/stapel-core/src/spec_delta.rs`.
9. The refusals of the close (AC-12; test `close_delta::close_refusals`): RED in
   `crates/stapel-cli/tests/close_delta.rs`; GREEN in `crates/stapel-cli/src/close.rs` and
   `crates/stapel-core/src/spec_delta.rs`.
10. The writes of the close (AC-18; test `close_delta::close_write_failure`): RED in
   `crates/stapel-cli/tests/close_delta.rs`; GREEN in `crates/stapel-cli/src/close.rs`.
11. The Delta ids in the links (AC-19; tests `spec_delta::delta_ids_in_links`,
   `check_spec::delta_ids_at_the_commit`): RED in `crates/stapel-cli/tests/spec_delta.rs` and
   `crates/stapel-cli/tests/check_spec.rs`; GREEN in `crates/stapel-cli/src/spec_check.rs` and
   `crates/stapel-core/src/spec_delta.rs`. After the GREEN, a coverage commit `step 11 coverage:` adds
   only the test function `spec_delta::no_delta_as_before` (AC-1).
12. The next action of a broken Delta (AC-16; test `spec_delta::ok_refuses_a_broken_delta`): RED
   extends the test: with a Delta finding and a fresh page, `stapel next` names `write-section` of the
   Description, not `confirm`; GREEN in `crates/stapel-core/src/next.rs` and
   `crates/stapel-cli/src/next.rs`.
13. Fix XR1-1, a New capability path with `..` (AC-5; test `spec_delta::new_capability`): RED extends
   the test with a path of an empty, `.` or `..` component and an absolute path; GREEN in
   `crates/stapel-core/src/spec_delta.rs`.
14. Fix XR1-2, a new file is always linked (AC-17; test `spec_delta_read::reads_and_merges`): RED
   extends the test: `close_writes` marks a New capability file as new; GREEN in
   `crates/stapel-core/src/spec_delta.rs` and `crates/stapel-cli/src/close.rs`.
15. Fix XR1-3, a stale base with a broken Delta (AC-16; test `spec_delta::changed_base_waits`): RED
   extends the test: after a REMOVED requirement is deleted by hand, `stapel next` names
   `write-section` before and after `stapel page`; GREEN in `crates/stapel-core/src/next.rs`.
16. Fix XR1-4, the close without `[spec]` (AC-12; test `close_delta::close_refusals`): RED extends the
   test with a Delta in a project without `[spec]`; GREEN in `crates/stapel-core/src/spec_delta.rs`.
17. Fix XR1-5, one reading of the Delta (AC-15, AC-19; test `spec_delta::delta_placement`): RED extends
   the test with a trailing blank and a renamed description section; GREEN in
   `crates/stapel-cli/src/lint.rs` and `crates/stapel-core/src/spec_delta.rs`.
18. Fix XR2-2, a test of the linked new file (AC-17; test `spec_delta_read::reads_and_merges`): RED
   extends the test: `spec_delta::create_new` with a file at the path refuses with
   `close: <path> exists` and keeps the file; GREEN moves the new-file write of `put` into it, in
   `crates/stapel-core/src/spec_delta.rs` and `crates/stapel-cli/src/close.rs`.

## Review

Reviewers: round 1 stapel-reviewer, stapel-external-reviewer (Opus) and stapel-drift (once, on the
whole ticket); rounds 2 and 3 stapel-reviewer and stapel-external-reviewer. Round 1 gave one HIGH
(XR1-1, a New capability path with `..`) and five MEDIUM; fix steps 13 to 17 closed XR1-1 to XR1-5,
and cr1-1 is no-change (the check suite ran the reached tests). Round 2 gave two MEDIUM: XR2-1 changed
the wording of AC-9, fix step 18 closed XR2-2. Round 3 gave no HIGH or MEDIUM. The LOW findings stay
open for the close; XR1-14 and XR1-15 are deferred by the person. No promise is about a screen, so no
stand ran. Every check ran with a case-sensitive `TMPDIR`; the last one passed at `da80038` with the
full suite of 1709 tests.

<!-- stapel:review:begin -->
Generated by stapel; edits between the markers are overwritten.

Findings:

| Stage | Round | Roles | HIGH | MEDIUM | LOW | False | Fates |
|---|---|---|---|---|---|---|---|
| spec-review | 1 | reviewer | 1 | 9 | 6 | 0 | defer 2, patch 14 |
| spec-review | 2 | reviewer | 0 | 3 | 5 | 0 | patch 8 |
| code-review | 1 | drift, external, reviewer | 1 | 5 | 18 | 0 | defer 17, no-change 2, patch 5 |
| code-review | 2 | external, reviewer | 0 | 2 | 9 | 0 | defer 9, patch 2 |
| code-review | 3 | external, reviewer | 0 | 0 | 3 | 0 | defer 3 |
| code-review | merge:c9475ec4 | reviewer | 0 | 0 | 1 | 0 | defer 1 |
| dependency | STP-71:2140c9ef:b89ae607 | depends | 1 | 1 | 0 | 0 | patch 2 |

Check runs:

| Level | Result | Commit | At | Steps |
|---|---|---|---|---|
| head | pass | da80038 | 2026-12-22T11:08:29Z | cached 17, pass 1 |
<!-- stapel:review:end -->

## Summary

STP-72 adds the spec delta: a `### Spec delta` subsection of the Description with New capability,
ADDED, MODIFIED and REMOVED blocks; lint findings for its form, its ids, new capability paths and the
merged tree; the delta as the first part of `page.md`; the Base record of `stapel ok` and the wait of a
changed requirement; the merge of the close into the tree and `.stapel/spec-hashes.jsonl` through
temporary files, links and renames with put-back on failure; and the ADDED and REMOVED ids in the link
rules of STP-71 (AC-19, after the merge of STP-71). 18 Plan steps: 11 planned, 1 added before code
review (step 12), 6 fix steps after code review (13 to 18).

Agent decisions for the person to overrule (Decisions, 2026-12-21 and 2026-12-22): SR1-1 to SR2-7 of
the spec review; DEP-1 (delta ids in the link rules, also for a Delta with a finding) and DEP-2
(fixtures with a Req column and `Mark: read`); `touched_ids` as a coverage test; AC-13 as two lint
runs; the close checks the Base record only when the confirmation has one; a broken Delta makes
`stapel next` name `write-section` of the Description, also with a stale base (AC-9, AC-16).

Deferred: SR1-13 and SR1-16 (spec review, outside); XR1-14 (the guard and the build permit do not see a
stale base) and XR1-15 (the plan items 5.5a, 5.6 and 5.7 of the ledger decision of 2026-12-22 are in
this branch) by the person; every open LOW of code review by the person, as candidates for ticket 5 of
6.4 (close write robustness, one reading of the Delta, the Hashes file messages, `next` and links).
